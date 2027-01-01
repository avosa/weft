//! Reading a DTCG 2025.10 token file: groups, inherited types, aliases and composite values.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use diag::{Code, Diagnostic, Span};
use ir::TokenKind;
use serde_json::{Map, Value};

use crate::value::{Color, FontWeight, TokenValue, Typography};

/// One token as it was written, before aliases are followed.
#[derive(Clone, Debug, PartialEq)]
pub struct RawToken {
    /// The `$type` in force, inherited from the nearest group that declared one.
    pub ty: Option<String>,
    /// The `$value`, exactly as written.
    pub value: Value,
    /// The `$description`, carried into the generated token files.
    pub description: Option<String>,
}

/// Every token in one file, keyed by its dotted path.
#[derive(Clone, Debug, Default)]
pub struct RawFile {
    /// The tokens, in the order a reader walks them.
    pub tokens: BTreeMap<String, RawToken>,
    /// The file they came from.
    pub path: PathBuf,
}

/// Read a DTCG file into raw tokens, reporting anything that is not a token.
pub fn read(path: &Path, text: &str) -> Result<RawFile, Diagnostic> {
    let root: Value = serde_json::from_str(text).map_err(|error| {
        Diagnostic::error(Code::TokenFileInvalid)
            .message(format!("this is not JSON: {error}"))
            .at(path, Span::ZERO, "here")
    })?;
    let Value::Object(object) = root else {
        return Err(Diagnostic::error(Code::TokenFileInvalid)
            .message("a token file is a JSON object of groups and tokens")
            .at(path, Span::ZERO, "here"));
    };

    let mut file = RawFile {
        tokens: BTreeMap::new(),
        path: path.to_path_buf(),
    };
    walk(&object, "", None, &mut file);
    if file.tokens.is_empty() {
        return Err(Diagnostic::error(Code::TokenFileInvalid)
            .message("this token file holds no tokens")
            .at(path, Span::ZERO, "here")
            .help(
                "a token is an object with a `$value`, inside a group such as `color` or `space`",
            ));
    }
    Ok(file)
}

/// Walk one group, carrying the `$type` in force down into it.
fn walk(object: &Map<String, Value>, prefix: &str, inherited: Option<&str>, out: &mut RawFile) {
    let declared = object.get("$type").and_then(Value::as_str);
    let ty = declared.or(inherited);

    if let Some(value) = object.get("$value") {
        out.tokens.insert(
            prefix.to_owned(),
            RawToken {
                ty: ty.map(ToOwned::to_owned),
                value: value.clone(),
                description: object
                    .get("$description")
                    .and_then(Value::as_str)
                    .map(ToOwned::to_owned),
            },
        );
        return;
    }

    for (key, child) in object {
        // Keys beginning with a dollar are metadata, never a nested group.
        if key.starts_with('$') {
            continue;
        }
        if let Value::Object(child) = child {
            let path = if prefix.is_empty() {
                key.clone()
            } else {
                format!("{prefix}.{key}")
            };
            walk(child, &path, ty, out);
        }
    }
}

/// Follow every alias, so each token holds a literal value.
///
/// Runs in time linear in the number of tokens: each one is resolved once and remembered, and a
/// chain that returns to where it started is reported rather than followed.
pub fn resolve_aliases(file: &mut RawFile) -> Vec<Diagnostic> {
    let names: Vec<String> = file.tokens.keys().cloned().collect();
    let mut errors = Vec::new();
    let mut done: BTreeMap<String, bool> = BTreeMap::new();
    for name in names {
        let mut chain = Vec::new();
        resolve_one(file, &name, &mut chain, &mut done, &mut errors);
    }
    errors
}

fn resolve_one(
    file: &mut RawFile,
    name: &str,
    chain: &mut Vec<String>,
    done: &mut BTreeMap<String, bool>,
    errors: &mut Vec<Diagnostic>,
) {
    if done.get(name).copied().unwrap_or(false) {
        return;
    }
    if chain.iter().any(|n| n == name) {
        chain.push(name.to_owned());
        errors.push(
            Diagnostic::error(Code::TokenFileInvalid)
                .message(format!(
                    "these tokens refer to each other in a circle: {}",
                    chain.join(" -> ")
                ))
                .at(&file.path, Span::ZERO, "here")
                .help("point one of them at a literal value"),
        );
        done.insert(name.to_owned(), true);
        return;
    }

    let Some(target) = alias_of(file.tokens.get(name)) else {
        done.insert(name.to_owned(), true);
        return;
    };

    chain.push(name.to_owned());
    resolve_one(file, &target, chain, done, errors);
    chain.pop();

    let resolved = file.tokens.get(&target).cloned();
    match resolved {
        Some(source) => {
            if let Some(token) = file.tokens.get_mut(name) {
                token.value = source.value;
                // A token keeps its own type when it declares one, so an alias may be read as a
                // radius where the token it points at is a dimension.
                if token.ty.is_none() {
                    token.ty = source.ty;
                }
            }
        }
        None => errors.push(
            Diagnostic::error(Code::UnknownToken)
                .message(format!(
                    "`{name}` refers to `{target}`, which no token declares"
                ))
                .at(&file.path, Span::ZERO, "here")
                .help(
                    diag::did_you_mean(&target, file.tokens.keys().map(String::as_str))
                        .unwrap_or_else(|| {
                            "check the name against the tokens in this file".to_owned()
                        }),
                ),
        ),
    }
    done.insert(name.to_owned(), true);
}

/// The token an alias points at, written `{group.name}`.
fn alias_of(token: Option<&RawToken>) -> Option<String> {
    let text = token?.value.as_str()?;
    let inner = text.strip_prefix('{')?.strip_suffix('}')?;
    (!inner.is_empty()).then(|| inner.to_owned())
}

/// Turn a raw token into a value, given the group its path begins with.
pub fn interpret(
    path: &Path,
    name: &str,
    token: &RawToken,
    kind: TokenKind,
) -> Result<TokenValue, Diagnostic> {
    let bad = |what: &str| {
        Diagnostic::error(Code::TokenFileInvalid)
            .message(format!("`{name}` is not {what}"))
            .at(path, Span::ZERO, "here")
    };

    if let Some(declared) = &token.ty
        && declared != kind.dtcg_type()
        && !crosses(declared, kind)
    {
        return Err(Diagnostic::error(Code::TokenTypeMismatch)
            .message(format!(
                "`{name}` is in the `{}` group, so it has to be a {}, not a {declared}",
                kind.prefix(),
                kind.dtcg_type()
            ))
            .at(path, Span::ZERO, "here")
            .help(format!(
                "move it to the group `{declared}` names, or change its `$type`"
            )));
    }

    match kind {
        TokenKind::Color => color(&token.value)
            .map(|color| TokenValue::Color { color })
            .ok_or_else(|| bad("a colour such as \"#1c1c1e\" or a DTCG colour object")),
        TokenKind::Dimension | TokenKind::Radius => dimension(&token.value)
            .map(|value| TokenValue::Dimension { value })
            .ok_or_else(|| bad("a length such as \"12px\" or { \"value\": 12, \"unit\": \"px\" }")),
        TokenKind::Duration => duration(&token.value)
            .map(|milliseconds| TokenValue::Duration { milliseconds })
            .ok_or_else(|| bad("a duration such as \"200ms\"")),
        TokenKind::Number => token
            .value
            .as_f64()
            .map(|value| TokenValue::Number { value })
            .ok_or_else(|| bad("a number")),
        TokenKind::Gradient => gradient(&token.value)
            .map(|gradient| TokenValue::Gradient {
                gradient: Box::new(gradient),
            })
            .ok_or_else(|| {
                bad("a fill such as { \"direction\": \"diagonal\", \"stops\": \
                     [{ \"color\": \"#6c5ce7\", \"position\": 0 }, \
                     { \"color\": \"#ff6b5e\", \"position\": 1 }] }")
            }),
        TokenKind::Curve => curve(&token.value)
            .map(|points| TokenValue::Curve { points })
            .ok_or_else(|| bad("a cubic bézier such as [0.42, 0, 0.58, 1]")),
        TokenKind::Typography => typography(&token.value)
            .map(|typography| TokenValue::Typography {
                typography: Box::new(typography),
            })
            .ok_or_else(|| bad("a text style with at least a `fontSize`")),
    }
}

/// A cubic bézier: the four numbers of its two control points, as DTCG writes them.
fn curve(value: &Value) -> Option<[f64; 4]> {
    let array = value.as_array()?;
    if array.len() != 4 {
        return None;
    }
    let mut points = [0.0; 4];
    for (at, number) in array.iter().enumerate() {
        points[at] = number.as_f64()?;
    }
    Some(points)
}

/// A fill that runs between colours: which way it runs, and the colours it runs between.
fn gradient(value: &Value) -> Option<crate::Gradient> {
    let object = value.as_object()?;
    let direction = match object
        .get("direction")
        .and_then(Value::as_str)
        .unwrap_or("down")
    {
        "down" => crate::Direction::Down,
        "across" => crate::Direction::Across,
        "diagonal" => crate::Direction::Diagonal,
        _ => return None,
    };
    let listed = object.get("stops")?.as_array()?;
    // Two is the fewest a fill can run between; one colour is a colour.
    if listed.len() < 2 {
        return None;
    }
    let mut stops = Vec::with_capacity(listed.len());
    for (index, entry) in listed.iter().enumerate() {
        let entry = entry.as_object()?;
        let color = color(entry.get("color")?)?;
        // A stop with no position is spread evenly between the ones that have none.
        let position = entry
            .get("position")
            .and_then(Value::as_f64)
            .unwrap_or_else(|| {
                #[expect(clippy::cast_precision_loss, reason = "a stop count is small")]
                let spread = index as f64 / (listed.len() - 1).max(1) as f64;
                spread
            });
        stops.push(crate::Stop { color, position });
    }
    Some(crate::Gradient { direction, stops })
}

/// Whether a declared type is allowed in this group even though the names differ.
fn crosses(declared: &str, kind: TokenKind) -> bool {
    matches!(
        (declared, kind),
        ("dimension", TokenKind::Radius | TokenKind::Dimension)
            | ("borderRadius", TokenKind::Radius)
            | ("fontSize", TokenKind::Dimension)
            | ("number", TokenKind::Number)
    )
}

/// A colour, written as hex or as the DTCG object form.
fn color(value: &Value) -> Option<Color> {
    if let Some(text) = value.as_str() {
        return Color::parse_hex(text.trim());
    }
    let object = value.as_object()?;
    if let Some(hex) = object.get("hex").and_then(Value::as_str) {
        return Color::parse_hex(hex.trim());
    }
    let components = object.get("components")?.as_array()?;
    if components.len() < 3 {
        return None;
    }
    let channel = |i: usize| components[i].as_f64();
    let alpha = object.get("alpha").and_then(Value::as_f64).unwrap_or(1.0);
    Some(Color::from_components(
        [channel(0)?, channel(1)?, channel(2)?],
        alpha,
    ))
}

/// A length in density-independent units, written as a string, a number or the object form.
fn dimension(value: &Value) -> Option<f64> {
    if let Some(number) = value.as_f64() {
        return Some(number);
    }
    if let Some(text) = value.as_str() {
        return parse_measure(
            text,
            &[("px", 1.0), ("dp", 1.0), ("pt", 1.0), ("rem", 16.0)],
        );
    }
    let object = value.as_object()?;
    let number = object.get("value")?.as_f64()?;
    let unit = object.get("unit").and_then(Value::as_str).unwrap_or("px");
    match unit {
        "px" | "dp" | "pt" => Some(number),
        // One rem is sixteen CSS pixels, which is the density-independent unit on every platform.
        "rem" | "em" => Some(number * 16.0),
        _ => None,
    }
}

/// A duration in milliseconds.
fn duration(value: &Value) -> Option<f64> {
    if let Some(number) = value.as_f64() {
        return Some(number);
    }
    if let Some(text) = value.as_str() {
        return parse_measure(text, &[("ms", 1.0), ("s", 1000.0)]);
    }
    let object = value.as_object()?;
    let number = object.get("value")?.as_f64()?;
    match object.get("unit").and_then(Value::as_str).unwrap_or("ms") {
        "ms" => Some(number),
        "s" => Some(number * 1000.0),
        _ => None,
    }
}

/// A number with a unit, scaled to the unit Weft stores.
///
/// Units are tried longest first, so `rem` is never read as the `em` inside it.
fn parse_measure(text: &str, units: &[(&str, f64)]) -> Option<f64> {
    let text = text.trim();
    let mut ordered: Vec<&(&str, f64)> = units.iter().collect();
    ordered.sort_by_key(|(unit, _)| std::cmp::Reverse(unit.len()));
    for (unit, scale) in ordered {
        if let Some(number) = text.strip_suffix(unit) {
            return number.trim().parse::<f64>().ok().map(|n| n * scale);
        }
    }
    text.parse::<f64>().ok()
}

/// A composite text style.
fn typography(value: &Value) -> Option<Typography> {
    let object = value.as_object()?;
    let size = object.get("fontSize").and_then(dimension)?;
    let families = match object.get("fontFamily") {
        Some(Value::String(one)) => vec![one.clone()],
        Some(Value::Array(many)) => many
            .iter()
            .filter_map(|v| v.as_str().map(ToOwned::to_owned))
            .collect(),
        _ => Vec::new(),
    };
    let weight = match object.get("fontWeight") {
        Some(Value::Number(n)) => n
            .as_u64()
            .and_then(|v| u16::try_from(v).ok())
            .map_or(FontWeight::REGULAR, FontWeight),
        Some(Value::String(name)) => FontWeight::from_name(name).unwrap_or(FontWeight::REGULAR),
        _ => FontWeight::REGULAR,
    };
    Some(Typography {
        families,
        size,
        weight,
        line_height: object
            .get("lineHeight")
            .and_then(line_height)
            .map(|v| v * size_factor(v, size)),
        letter_spacing: object.get("letterSpacing").and_then(dimension),
    })
}

/// A line height, which DTCG allows as a multiple of the font size or as a length.
fn line_height(value: &Value) -> Option<f64> {
    dimension(value)
}

/// A line height below four is a multiple of the size, not a length; above it, it is a length.
fn size_factor(line_height: f64, size: f64) -> f64 {
    if line_height < 4.0 { size } else { 1.0 }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn file(text: &str) -> RawFile {
        read(Path::new("weft/tokens.json"), text).unwrap()
    }

    #[test]
    fn reads_groups_and_inherits_the_type() {
        let f = file(
            r##"{
              "color": { "$type": "color", "surface": { "$value": "#1c1c1e" },
                         "brand": { "primary": { "$value": "#0a84ff" } } },
              "space": { "$type": "dimension", "md": { "$value": "12px" } }
            }"##,
        );
        assert_eq!(f.tokens.len(), 3);
        assert_eq!(f.tokens["color.surface"].ty.as_deref(), Some("color"));
        assert_eq!(f.tokens["color.brand.primary"].ty.as_deref(), Some("color"));
        assert_eq!(f.tokens["space.md"].ty.as_deref(), Some("dimension"));
    }

    #[test]
    fn a_token_declares_its_own_type_over_the_group() {
        let f = file(
            r#"{ "space": { "$type": "dimension",
                 "gap": { "$type": "number", "$value": 2 } } }"#,
        );
        assert_eq!(f.tokens["space.gap"].ty.as_deref(), Some("number"));
    }

    #[test]
    fn keeps_the_description_for_the_generated_files() {
        let f = file(
            r##"{ "color": { "$type": "color", "surface":
                 { "$value": "#fff", "$description": "Behind everything" } } }"##,
        );
        assert_eq!(
            f.tokens["color.surface"].description.as_deref(),
            Some("Behind everything")
        );
    }

    #[test]
    fn follows_an_alias_chain() {
        let mut f = file(
            r##"{ "color": { "$type": "color",
                 "ink": { "$value": "#111111" },
                 "text": { "$value": "{color.ink}" },
                 "title": { "$value": "{color.text}" } } }"##,
        );
        assert!(resolve_aliases(&mut f).is_empty());
        assert_eq!(f.tokens["color.title"].value.as_str(), Some("#111111"));
        assert_eq!(f.tokens["color.text"].value.as_str(), Some("#111111"));
    }

    #[test]
    fn reports_a_circle_rather_than_following_it() {
        let mut f = file(
            r#"{ "color": { "$type": "color",
                 "a": { "$value": "{color.b}" },
                 "b": { "$value": "{color.a}" } } }"#,
        );
        let errors = resolve_aliases(&mut f);
        assert!(!errors.is_empty());
        assert!(
            errors[0].message.contains("in a circle"),
            "{}",
            errors[0].message
        );
    }

    #[test]
    fn reports_an_alias_to_nothing_and_suggests_the_name() {
        let mut f = file(
            r##"{ "color": { "$type": "color",
                 "surface": { "$value": "#fff" },
                 "card": { "$value": "{color.surfce}" } } }"##,
        );
        let errors = resolve_aliases(&mut f);
        assert_eq!(errors.len(), 1);
        assert!(
            errors[0].help.as_deref().unwrap().contains("color.surface"),
            "{errors:?}"
        );
    }

    #[test]
    fn reads_a_colour_in_every_form() {
        let hex = RawToken {
            ty: None,
            value: Value::from("#0a84ff"),
            description: None,
        };
        assert_eq!(
            interpret(Path::new("t.json"), "color.accent", &hex, TokenKind::Color).unwrap(),
            TokenValue::Color {
                color: Color::rgb(0x0a, 0x84, 0xff)
            }
        );
        let object = RawToken {
            ty: None,
            value: serde_json::json!({ "colorSpace": "srgb", "components": [1.0, 0.0, 0.0], "alpha": 0.5 }),
            description: None,
        };
        let value = interpret(
            Path::new("t.json"),
            "color.accent",
            &object,
            TokenKind::Color,
        )
        .unwrap();
        assert_eq!(value.color().unwrap().red, 255);
        assert_eq!(value.color().unwrap().alpha, 128);
    }

    #[test]
    fn reads_a_length_in_every_form() {
        let check = |value: Value, expected: f64| {
            let token = RawToken {
                ty: None,
                value,
                description: None,
            };
            let got = interpret(
                Path::new("t.json"),
                "space.md",
                &token,
                TokenKind::Dimension,
            )
            .unwrap()
            .dimension()
            .unwrap();
            assert!((got - expected).abs() < f64::EPSILON, "{got} != {expected}");
        };
        check(Value::from(12), 12.0);
        check(Value::from("12px"), 12.0);
        check(Value::from("12dp"), 12.0);
        check(Value::from("1rem"), 16.0);
        check(serde_json::json!({ "value": 12, "unit": "px" }), 12.0);
        check(serde_json::json!({ "value": 1.5, "unit": "rem" }), 24.0);
    }

    #[test]
    fn rem_is_never_read_as_the_em_inside_it() {
        assert_eq!(
            parse_measure("1rem", &[("rem", 16.0), ("em", 16.0)]),
            Some(16.0)
        );
        assert_eq!(
            parse_measure("2em", &[("rem", 16.0), ("em", 16.0)]),
            Some(32.0)
        );
    }

    #[test]
    fn reads_a_duration_in_seconds_and_milliseconds() {
        let check = |value: Value, expected: f64| {
            let token = RawToken {
                ty: None,
                value,
                description: None,
            };
            let got = interpret(
                Path::new("t.json"),
                "duration.quick",
                &token,
                TokenKind::Duration,
            )
            .unwrap();
            assert_eq!(
                got,
                TokenValue::Duration {
                    milliseconds: expected
                }
            );
        };
        check(Value::from("200ms"), 200.0);
        check(Value::from("0.2s"), 200.0);
        check(serde_json::json!({ "value": 300, "unit": "ms" }), 300.0);
    }

    #[test]
    fn reads_a_composite_text_style() {
        let token = RawToken {
            ty: Some("typography".into()),
            value: serde_json::json!({
                "fontFamily": ["Inter", "system-ui"],
                "fontSize": "17px",
                "fontWeight": "semibold",
                "lineHeight": 1.4,
                "letterSpacing": "0.2px"
            }),
            description: None,
        };
        let value = interpret(
            Path::new("t.json"),
            "type.headline",
            &token,
            TokenKind::Typography,
        )
        .unwrap();
        let style = value.typography().unwrap();
        assert_eq!(style.families, vec!["Inter", "system-ui"]);
        assert!((style.size - 17.0).abs() < f64::EPSILON);
        assert_eq!(style.weight, FontWeight(600));
        assert!((style.line_height.unwrap() - 23.8).abs() < 0.001);
        assert!((style.letter_spacing.unwrap() - 0.2).abs() < f64::EPSILON);
    }

    #[test]
    fn a_line_height_written_as_a_length_stays_one() {
        let token = RawToken {
            ty: None,
            value: serde_json::json!({ "fontSize": 17, "lineHeight": "24px" }),
            description: None,
        };
        let value = interpret(
            Path::new("t.json"),
            "type.body",
            &token,
            TokenKind::Typography,
        )
        .unwrap();
        assert!((value.typography().unwrap().line_height.unwrap() - 24.0).abs() < f64::EPSILON);
    }

    #[test]
    fn a_wrong_type_names_the_group_it_belongs_in() {
        let token = RawToken {
            ty: Some("color".into()),
            value: Value::from("#fff"),
            description: None,
        };
        let error = interpret(
            Path::new("t.json"),
            "space.md",
            &token,
            TokenKind::Dimension,
        )
        .unwrap_err();
        assert_eq!(error.code, Code::TokenTypeMismatch);
        assert!(
            error.message.contains("has to be a dimension"),
            "{}",
            error.message
        );
    }

    #[test]
    fn a_dimension_is_accepted_in_the_radius_group() {
        let token = RawToken {
            ty: Some("dimension".into()),
            value: Value::from("8px"),
            description: None,
        };
        assert!(interpret(Path::new("t.json"), "radius.lg", &token, TokenKind::Radius).is_ok());
    }

    #[test]
    fn an_unreadable_value_says_what_it_should_look_like() {
        let token = RawToken {
            ty: None,
            value: Value::from("blue"),
            description: None,
        };
        let error = interpret(
            Path::new("t.json"),
            "color.accent",
            &token,
            TokenKind::Color,
        )
        .unwrap_err();
        assert!(error.message.contains("#1c1c1e"), "{}", error.message);
    }

    #[test]
    fn an_empty_file_is_reported() {
        let error = read(Path::new("t.json"), "{}").unwrap_err();
        assert!(
            error.message.contains("holds no tokens"),
            "{}",
            error.message
        );
        assert!(read(Path::new("t.json"), "[]").is_err());
        assert!(read(Path::new("t.json"), "nonsense").is_err());
    }
}
