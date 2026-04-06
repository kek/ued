#[tokio::main]
async fn main() -> color_eyre::Result<()> {
    color_eyre::install()?;
    let mut app = ued::app::App::new();
    if let Some(path) = std::env::args().nth(1) {
        app.open_file(&path)?;
    }
    let mut terminal = ued::terminal::init()?;
    let result = app.run(&mut terminal).await;
    ued::terminal::restore(&mut terminal)?;
    result
}
