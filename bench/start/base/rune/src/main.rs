use rune::{AppSpec, text};

fn main() {
    rune::run(AppSpec::new("App", (800.0, 560.0), || (), |_: &(), _| text("Hello")));
}
