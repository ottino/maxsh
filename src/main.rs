//! maxsh — consola personal. H2: TUI full-screen (ratatui).

mod app;
mod config;
mod pwsh;
mod repl;
mod ui;
mod window;

fn main() -> anyhow::Result<()> {
    window::open_own_window();

    // Si la TUI se cae, restaurar el terminal antes de imprimir el pánico.
    std::panic::set_hook(Box::new(|info| {
        let _ = ui::restore();
        eprintln!("maxsh: pánico: {info}");
    }));

    let mut terminal = ui::init()?;
    let result = app::App::new().run(&mut terminal);
    ui::restore()?;
    result
}
