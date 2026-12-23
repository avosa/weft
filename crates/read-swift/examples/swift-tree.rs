//! Reads one Swift component and prints what it became, for development.

fn main() {
    let path = std::path::Path::new("/tmp/SwiftCard.ui.swift");
    let text = std::fs::read_to_string(path).unwrap();
    let mut report = diag::Report::new();
    match read_swift::read(path, &text, &mut report) {
        Some(component) => {
            println!("name: {}", component.name);
            println!(
                "props: {:?}",
                component
                    .props
                    .iter()
                    .map(|p| (&p.name, p.ty.written()))
                    .collect::<Vec<_>>()
            );
            println!(
                "events: {:?}",
                component.events.iter().map(|e| &e.name).collect::<Vec<_>>()
            );
            println!(
                "state: {:?}",
                component.state.iter().map(|s| &s.name).collect::<Vec<_>>()
            );
            println!("elements: {}", component.body.element_count());
            println!(
                "{}",
                serde_json::to_string_pretty(&component.body)
                    .unwrap()
                    .chars()
                    .take(900)
                    .collect::<String>()
            );
        }
        None => println!("{}", report.render(diag::Color::Never, false)),
    }
    if !report.is_empty() {
        println!("{}", report.render(diag::Color::Never, false));
    }
}
