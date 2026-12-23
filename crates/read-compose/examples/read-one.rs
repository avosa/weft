//! Read one Swift component and print its IR, for looking at what a reader made.

fn main() {
    let path = std::env::args().nth(1).expect("a file to read");
    let path = std::path::PathBuf::from(path);
    let source = std::fs::read_to_string(&path).expect("the file reads");
    let mut report = diag::Report::new();
    let component = read_compose::read(&path, &source, &mut report);
    print!("{}", report.render(diag::Color::Auto, false));
    if let Some(component) = component {
        println!(
            "{}",
            serde_json::to_string_pretty(&component).expect("the IR serialises")
        );
    }
}
