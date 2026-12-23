//! Print a component as authoring source in one language, for looking at the output.

fn main() {
    let mut args = std::env::args().skip(1);
    let path = args.next().expect("a file to read");
    let language = args.next().expect("a language to write");
    let source = std::fs::read_to_string(&path).expect("the file reads");
    let path = std::path::PathBuf::from(&path);
    let mut report = diag::Report::new();
    let extension = path
        .extension()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_owned();
    let component = match extension.as_str() {
        "vue" => read_vue::read(&path, &source, &mut report),
        "swift" => read_swift::read(&path, &source, &mut report),
        _ => read_compose::read(&path, &source, &mut report),
    };
    print!("{}", report.render(diag::Color::Auto, false));
    let component = component.expect("a component");
    let language = language.parse().expect("a language");
    print!("{}", author::write(&component, &language).expect("written"));
}
