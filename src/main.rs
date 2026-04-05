mod app;
mod terminal;

use color_eyre::Result;

fn main() -> Result<()> {
    color_eyre::install()?;

    let mut tui = terminal::init()?;
    let result = app::App::new().run(&mut tui);
    terminal::restore(&mut tui)?;

    result
}
