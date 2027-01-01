//! The error-code registry. Every diagnostic Weft can report is one row here, with the
//! long-form text `weft explain` prints.

use std::fmt;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

macro_rules! codes {
    ($( $variant:ident = $num:literal, $title:literal, $explain:literal; )*) => {
        /// A stable Weft diagnostic code.
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Serialize, Deserialize)]
        #[non_exhaustive]
        pub enum Code {
            $(
                #[doc = $title]
                $variant,
            )*
        }

        impl Code {
            /// Every code, in numeric order.
            pub const ALL: &'static [Code] = &[ $( Code::$variant ),* ];

            /// The four-digit number, without the leading `E`.
            pub const fn number(self) -> u16 {
                match self { $( Code::$variant => $num ),* }
            }

            /// The one-line title shown on the diagnostic's first line.
            pub const fn title(self) -> &'static str {
                match self { $( Code::$variant => $title ),* }
            }

            /// The long form `weft explain` prints.
            pub const fn explain(self) -> &'static str {
                match self { $( Code::$variant => $explain ),* }
            }
        }
    };
}

codes! {
    // Project and configuration.
    ConfigMissing = 1, "no weft.config in this directory or any parent",
        "Weft needs a weft.config at the root of your project. It names the toolchain versions \
         to generate for, the reference platform whose design the other two follow, and where \
         your components live.\n\nRun `weft init` in the root of your repository to write one.";
    ConfigInvalid = 2, "weft.config could not be read",
        "The file exists but is not valid TOML, or a key holds the wrong kind of value.\n\nThe \
         message names the key. Fix that line and run the command again. `weft init --force` \
         rewrites the file from scratch if you would rather start over.";
    ConfigUnknownKey = 3, "weft.config has a key Weft does not know",
        "Weft rejects keys it does not understand rather than ignoring them, so a typo in a \
         version or a path is never silently dropped.\n\nCheck the spelling against the key the \
         message suggests, or delete the line.";
    LockMismatch = 4, "weft.lock disagrees with weft.config",
        "weft.lock pins the exact Weft version and resolved toolchain profiles so every laptop \
         and CI machine generates identical code. The config has changed since the lock was \
         written.\n\nRun `weft upgrade` to resolve the new profiles and rewrite the lock, or \
         revert the config change.";
    ReferenceUnknown = 5, "the reference platform must be ios, android or web",
        "`[design] reference` names the platform whose design the other two follow. Its value is \
         one of `ios`, `android` or `web`.\n\nDesigners sign off on that platform; tokens and \
         brand components carry its design to the other two automatically.";
    TargetVersionUnsupported = 6, "this Weft release does not support that toolchain version",
        "Each Weft release supports the current stable toolchain and the previous major. The \
         message names the version it found and the range it accepts.\n\nEither lower the version \
         in `[targets]`, or upgrade Weft itself.";

    NoEmitterForTarget = 7, "nothing in this build writes that target",
        "A target is an identifier, and what it means is carried by the emitter registered for \
         it. This build has no emitter for the one named.\n\nWeft ships three targets. A fourth \
         is a crate that implements one trait and registers itself, and needs no change to Weft \
         itself: see docs/extending.md.";

    ExtensionFailed = 8, "an extension this project declares could not be used",
        "A target Weft does not carry itself is a command a project declares, which Weft runs and \
         exchanges JSON with. This one could not be run, answered nothing Weft understands, or \
         speaks a protocol another Weft release spoke.\n\nThe protocol version travels in every \
         message in both directions, so an extension always says which release it was built for \
         rather than failing in the middle of a build: see docs/extending.md.";

    CapabilityInvalid = 9, "a declared capability could not be read",
        "A capability is something the application does rather than something Weft draws: take a \
         photo, take a payment, make the phone tap back. A project declares what goes in, what \
         comes back, what can go wrong and whether it can be given up on, and Weft writes the \
         protocol each platform implements.\n\nThis declaration could not be read, says nothing \
         about what it is for, or names a type Weft does not write.";

    AdapterArgumentUnknown = 10, "an adapter is handed something it does not take",
        "An adapter is written by hand on each platform, so Weft cannot read its signature. A \
         declaration that says what it takes gets what it is handed checked against that, \
         instead of producing a call the platform's own compiler then refuses.\n\nWhat is said \
         around an element — where it sits, how big it is, what it is padded by — is never an \
         argument, so a ground or a corner on an adapter belongs to a box around it rather than \
         to the adapter itself.";

    // Reading a source file.
    SyntaxError = 100, "this file could not be parsed",
        "The authoring language's own parser rejected this file, so Weft never reached the \
         subset rules. Fix the syntax error first.";
    MissingTemplate = 101, "a Weft component needs a template",
        "A `*.ui.vue` component is a single-file component with a `<template>` block. Weft reads \
         the template to build the view tree.";
    MissingScript = 102, "a Weft component needs a script setup block",
        "Props and emits are declared in `<script setup lang=\"ts\">`. A component with no inputs \
         still needs the block, so the generated Swift, Kotlin and Vue agree on its signature.";
    DuplicateBlock = 103, "this block appears twice",
        "A single-file component has at most one `<template>`, one `<script setup>` and one \
         `<style>` block.";
    UnclosedTag = 104, "this tag is never closed",
        "Every element in a Weft template is either closed with a matching end tag or written as \
         a self-closing tag.";
    UnexpectedEndTag = 105, "this end tag closes nothing",
        "The end tag does not match the element that is open here. Check for a tag closed twice, \
         or one closed in the wrong order.";

    NotAComponent = 106, "this file declares no Weft component",
        "A file that declares no component is not a broken component: most of any codebase is \
         models, services and tests, and a view that has not been converted yet is a view that has \
         not been converted yet.\n\n`weft audit` counts these apart from the files it could not \
         read, because a number that lumps them together says a codebase is nought per cent ready \
         when it is nothing of the kind.";

    // The subset.
    RawHtmlTag = 200, "raw HTML tags are not part of the Weft subset",
        "A Weft template uses only Weft primitives and components you have registered, because a \
         `<div>` has no meaning on iOS or Android.\n\nUse `VStack`, `HStack`, `ZStack`, `Text`, \
         `Image`, `Button`, `List`, `Spacer` or `Scroll`, or register one of your own components \
         as an adapter.";
    UnknownComponent = 201, "no primitive or registered component has this name",
        "The tag is capitalised, so Weft looked for a component, and found neither a primitive \
         nor an adapter with that name.\n\nRegister your component in `adapters/`, or check the \
         spelling against the suggestion in the message.";
    UnknownDirective = 202, "this directive is not part of the Weft subset",
        "Weft supports `v-if`, `v-else-if`, `v-else`, `v-for`, `v-show`, `v-bind` (including the \
         `:` shorthand) and `v-on` (including the `@` shorthand).\n\nAnything else, including \
         `v-html` and custom directives, has no equivalent on native platforms.";
    UnsupportedExpression = 203, "this expression cannot be translated to all three platforms",
        "Weft translates a restricted expression grammar: literals, properties, indexing, calls \
         on known helpers, arithmetic, comparison, logical operators and the conditional \
         operator.\n\nMove anything larger into a native view model and pass the result in as a \
         prop.";
    UnsupportedStatement = 204, "this statement is not allowed in a Weft component",
        "`<script setup>` holds imports, `defineProps`, `defineEmits`, `ref`, `computed` and \
         simple local functions. Data loading, navigation and business logic stay in native \
         code.";
    FreeFormStyle = 205, "styling comes from tokens, not free-form CSS",
        "A hard-coded colour, size or font cannot follow the reference platform's design, and \
         CSS has no meaning in SwiftUI or Compose.\n\nUse a token prop such as `space.md` or \
         `color.surface`. Add a token if the value you need is missing.";
    TextOutsideText = 206, "text has to sit inside a Text element",
        "Loose characters in a template have no node to carry type, colour and accessibility on \
         the native platforms.\n\nWrap the text in `<Text>`.";
    UnsupportedChildren = 207, "this element does not take children",
        "The message names what the element accepts. `Image` and `Spacer` are leaves; `Text` \
         takes text and inline elements only.";

    // Types and props.
    PropTypeUnsupported = 300, "this prop type has no equivalent on all three platforms",
        "A prop is a string, number, boolean, a token type, an enum of string literals, an \
         imported model type, an array of any of those, or a function type for a callback.\n\n\
         Anything else cannot be written as a Swift `let`, a Kotlin parameter and a Vue prop at \
         once.";
    PropUndeclared = 301, "this template reads a prop that is not declared",
        "Every value a template reads comes from `defineProps`, a `ref`, a `computed` or a \
         `v-for` binding, so the generated Swift and Kotlin can declare it.";
    EmitUndeclared = 302, "this template emits an event that is not declared",
        "Declare the event in `defineEmits` so the generated code can expose a closure on iOS, a \
         lambda on Android and an emit on web.";
    DuplicateDeclaration = 303, "this name is declared twice",
        "Props, refs, computed values and `v-for` bindings share one namespace, because each \
         becomes one name in the generated code.";
    StateTypeUnsupported = 304, "local state has to hold a value Weft can type",
        "A `ref` holds a string, number, boolean or an enum of string literals, so the generated \
         code can write `@State`, `mutableStateOf` and `ref` with the same type.";
    ComponentPropUnknown = 305, "this component takes no prop of that name",
        "A component's props are its contract, and every target writes the call from them. The \
         message names the props it does declare.\n\nCheck the spelling, or declare the prop on \
         the component being used.";
    ComponentPropMissing = 306, "this component needs a prop that was not given",
        "A prop with no default and no optional type has to be given, because the generated Swift \
         initialiser, Kotlin call and Vue tag all require it.\n\nGive it a value, or give the \
         prop a default on the component being used.";
    ComponentEventUnknown = 307, "this component reports no event of that name",
        "A handler on a component listens for an event it declares. The message names the events \
         it does declare.\n\nCheck the spelling, or declare the event with `defineEmits` on the \
         component being used.";
    ComponentCycle = 308, "these components use each other in a circle",
        "A component that uses itself, directly or through others, would draw forever. The \
         message names the circle.\n\nBreak it by passing what differs in as a prop, or by \
         moving the shared part into a third component.";
    EnumCaseUnknown = 309, "this is not one of the names the value can hold",
        "A prop of a fixed set of names can only ever equal one of them, so comparing it with \
         anything else is a comparison that is always false on every platform.\n\nThe message \
         names the cases it does hold.";

    WholeAgainstFractional = 310, "a fractional value and a whole one in one expression",
        "Swift reads `amount == 0` against a fractional value by widening the literal, and Kotlin \
         reads the same line as a type error. Rather than pick one platform's rule and quietly \
         apply it to the other, Weft asks for the comparison to say which number it means.\n\nWrite \
         the literal as the fractional it stands for: `0.0` rather than `0`.";

    KeywordUnknown = 311, "this is not one of the names this property holds",
        "A property whose value is a name holds one from a fixed set, and each platform writes it \
         as a member of its own enumeration. A name outside the set compiles into a member that \
         does not exist — which the native compiler would catch, in generated code nobody wrote, \
         long after the line that caused it.\n\nThe message names every word the property \
         holds.";

    TokenNamespaceAsType = 312, "this is a set of tokens, not a type a prop can hold",
        "`WeftColor`, `WeftSpace`, `WeftType` and the rest are sets of tokens — names a value is \
         chosen from, never types a property is declared as. Read as a type, each becomes a model \
         the application is expected to provide, and the generated source then names a type nobody \
         wrote on any platform.\n\nDeclare the property as the kind of value it holds — `Color`, \
         `WeftLength`, `WeftCorner`, `WeftTextStyle`, `WeftSeconds`, `WeftFill` — and give it a \
         token from the matching set as its default.";

    // Tokens and adapters.
    UnknownToken = 400, "no token has this name",
        "Token names come from the DTCG file named in `[design] tokens`. The message suggests the \
         closest name that exists.";
    TokenTypeMismatch = 401, "this token is the wrong type for the property",
        "A spacing property takes a dimension token, a background takes a colour, and a type \
         style takes a typography token. The message names the type the property needs.";
    TokenFileInvalid = 402, "the design token file could not be read",
        "Weft reads DTCG 2025.10 JSON. The message names the token and what was wrong with it.";
    AdapterInvalid = 403, "this adapter is incomplete",
        "An adapter names a replacement for every platform you generate for, and is marked \
         `brand` (identical everywhere, driven by tokens) or `platform` (the native control).";
    ExternUnimplemented = 404, "nothing implements this extern component",
        "An `extern` component is declared in Weft and written by hand on each platform. Weft \
         generated the Swift protocol, Kotlin interface and Vue prop types; implement them in \
         your app.";

    ColorWithoutDarkForm = 405, "this colour has no dark form",
        "Every colour is reasoned about in light and dark before a component is called done. This \
         one is the same in both, which is right for a pure black or white and wrong for almost \
         everything else.\n\nGive it a value in the dark token layer, or confirm it is deliberate \
         by setting the same value there explicitly.";
    LiteralInVisualPosition = 406, "a length, colour or time here is a token, not a literal",
        "Spacing, padding, radii, colours and durations come from the design tokens, so every \
         target draws the same value and a change in the design is one edit. A number or a colour \
         written here is drawn on one platform the way it was typed and on another the way that \
         platform rounds it.\n\nName a token instead; the message suggests one that holds the same \
         value where one exists. A width or a height may stay a number: a fixed size is geometry, \
         and Weft holds it to every width class.";

    LowContrast = 407, "this text or glyph may not be readable on its ground",
        "A word is read at a contrast of 4.5 to 1 against what it is drawn on, in the light and in \
         the dark alike, and a large word or a glyph at 3 to 1. This one stands closer than that to the nearest ground a token names \
         above it, so some readers will not make it out.\n\nPick a foreground and a ground that \
         stand further apart in the appearance named, or give the word its own ground. A ground \
         nobody named is not judged.";
    DrawnWithoutToken = 408, "this draws with a token the project does not name",
        "A rule is drawn in `color.separator` and a waiting mark in `color.ink` on every target, \
         so the three platforms agree on a grey the device would otherwise choose. This project's \
         tokens do not name the one this element draws with.\n\nAdd the colour to the tokens, in \
         the light and in the dark, or give the element a `foreground` of its own where it takes \
         one.";

    // Adaptive layout.
    FixedWidthAboveCompact = 500, "a fixed width wider than compact cannot adapt",
        "A hard-coded width above 360 makes a component that only works on a phone, and stretches \
         or clips on a tablet and in a desktop browser.\n\nUse `fill`, `max`, or a dimension \
         token. If the width really is fixed, say so with `width=\"fixed(...)\"` and Weft will \
         hold you to it at every width class.";
    UnknownWidthClass = 501, "this is not one of the five width classes",
        "The classes are `compact` (under 600), `medium` (600 to 839), `expanded` (840 to 1199), \
         `large` (1200 to 1599) and `xlarge` (1600 and up), measured in density-independent \
         units.\n\nA class you leave out inherits the next smaller one.";
    AdaptiveSlotEmpty = 502, "an Adaptive element needs at least one class",
        "`Adaptive` switches structure by width class. Give it at least one named slot, and a \
         `compact` slot so the smallest width is always covered.";
    PhoneOnlyComponent = 503, "this component looks the same at every width",
        "It contains a list, grid or multi-column content but draws identically from phone to \
         desktop monitor. That is usually an oversight.\n\nGive one property a responsive value, \
         or mark the component `fixed-layout` to confirm it is intended.";

    DisabledWithoutTap = 504, "only something that answers a tap can be unreachable",
        "`disabled` says a control is there and cannot be acted on. On a plain container there is \
         nothing to stop: SwiftUI would pass it down to every child, Compose has nothing to put it \
         on, and the browser ignores it outside a form control — three different results from one \
         line, which is the thing Weft exists to prevent.\n\nSay it on the element that carries \
         the tap. To dim a whole group, use `opacity`.";

    DurationArithmetic = 505, "a length of time is named, not worked out",
        "A duration reaches each platform as that platform's own kind of value — seconds on iOS, \
         whole milliseconds on Android, a custom property on the web — and only two of those three \
         can be multiplied. On the web the result is a string times a number, which is nothing at \
         all, and only the web would show it.\n\nName the value you want in the token set. A \
         stagger, a delay and a dwell are design decisions somebody should be able to retune in \
         one file, not arithmetic spread through components.";

    SameArrangementTwice = 506, "another component already draws this arrangement",
        "Two components in this project draw the same tree: the same elements, nested the same \
         way, with the same things said around them. One of them is a second definition of the \
         other under a different name, which is the one duplicate a name can never \
         show.\n\nDraw the one that already exists, widening it with a property if this use \
         differs. Where the likeness is genuinely a coincidence, say so in a line above the \
         component and the check will take your word for it: `// twin of <name>: <why>`.";

    CappedAndFilled = 507, "a width is filled or capped, not both by a condition",
        "This width fills its parent down one branch of a condition and stops at a figure down the \
         other. Each platform says \"no cap\" its own way — `.infinity`, `Dp.Unspecified`, `none` — \
         and a condition choosing between one of those and a number is three different values of \
         three different kinds in one expression.\n\nSay the two shapes as two branches: draw the \
         thing that fills in one and the thing that is capped in the other. The reader of the \
         generated source then sees what it sees, and each platform writes a width of one kind.";

    SizeSaidTwice = 508, "this element says how wide, or how tall, twice",
        "One element here is given a size on the same axis twice. SwiftUI reads two frames as one \
         inside the other, the browser reads two widths as a mistake and keeps the last, and \
         Compose takes whichever modifier came first — three different pictures from one line, \
         which is the thing Weft exists to prevent.\n\nSay the inner size on the thing itself and \
         the outer one on a box around it, which is what the nesting means.";

    // Accessibility.
    MissingAccessibilityLabel = 600, "this control has no accessibility label",
        "An interactive element with no text needs a label, or it is unusable with VoiceOver, \
         TalkBack and a screen reader.\n\nAdd `a11y-label`.";
    TouchTargetTooSmall = 601, "this touch target is below the platform minimum",
        "iOS asks for 44 points and Android for 48 density-independent pixels. Weft pads a \
         control up to the minimum automatically unless you fix its size below it.";
    DecorativeImageUnmarked = 602, "an image is either described or marked decorative",
        "Add `a11y-label` if the image carries meaning, or `a11y-hidden` if it is decoration a \
         screen reader should skip.";

    // Ownership and generated files.
    GeneratedFileEdited = 700, "a generated file has been edited by hand",
        "Weft overwrites generated files on every build, so the edit will be lost. Changes go to \
         the one source file for the component.\n\n`weft transfer <Component> --to <language>` \
         makes another language the source. `weft eject <file>` turns a generated file into \
         ordinary hand-written code that Weft stops managing.";
    DuplicateComponentSource = 701, "this component has more than one source file",
        "Each component has exactly one source file, in one language; the other two are \
         generated. The message names the files.\n\nDelete the one you do not want to own, or run \
         `weft transfer` to pick.";
    ComponentNameMismatch = 702, "the component's name does not match its file",
        "`PostCard.ui.vue` declares `PostCard`. Matching the two keeps the generated Swift struct, \
         Kotlin function and Vue component findable from the file name.";

    // Versions and migration.
    IrVersionUnsupported = 800, "this Weft IR version cannot be read",
        "The file was produced by a newer Weft than the one running. Weft ships migrations \
         forward, never backward.\n\nUpgrade Weft, or regenerate the file from its source.";
    GeneratedByOlderWeft = 801, "this file was generated by an older Weft",
        "The generated code is stale. Run `weft build` to regenerate it, and review the diff.";
    DeprecatedSpelling = 802, "this spelling is deprecated",
        "The authoring API changed. Weft accepts both spellings for one full major release, so \
         nothing breaks today.\n\n`weft upgrade` rewrites it for you.";
}

impl Code {
    /// The code as it is printed and typed, such as `E0203`.
    pub fn as_string(self) -> String {
        format!("E{:04}", self.number())
    }
}

impl fmt::Display for Code {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "E{:04}", self.number())
    }
}

/// A code string that names no diagnostic.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct UnknownCode(pub String);

impl fmt::Display for UnknownCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "no Weft diagnostic is called {}", self.0)
    }
}

impl std::error::Error for UnknownCode {}

impl FromStr for Code {
    type Err = UnknownCode;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let digits = s.strip_prefix(['E', 'e']).unwrap_or(s);
        let number: u16 = digits.parse().map_err(|_| UnknownCode(s.to_owned()))?;
        Self::ALL
            .iter()
            .copied()
            .find(|c| c.number() == number)
            .ok_or_else(|| UnknownCode(s.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn codes_are_unique_and_ordered() {
        let mut last = 0;
        for code in Code::ALL {
            assert!(code.number() > last, "{code} is out of order");
            last = code.number();
        }
    }

    #[test]
    fn every_code_teaches() {
        for code in Code::ALL {
            assert!(!code.title().is_empty(), "{code} has no title");
            assert!(code.explain().len() > 60, "{code} has no long form");
            assert!(
                !code.title().ends_with('.'),
                "{code} title reads as a sentence fragment, without a full stop"
            );
        }
    }

    #[test]
    fn round_trips_through_text() {
        for code in Code::ALL {
            let text = code.as_string();
            assert_eq!(text.parse::<Code>().unwrap(), *code);
            assert_eq!(text.to_lowercase().parse::<Code>().unwrap(), *code);
        }
        assert!("E9999".parse::<Code>().is_err());
        assert!("nonsense".parse::<Code>().is_err());
    }
}
