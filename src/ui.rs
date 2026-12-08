//! Init/restore del terminal y render de la TUI (ratatui).
//!
//! Layout (mockup acordado):
//! ┌ log (scroll) ┐
//! ├ prompt ──────┤
//! └ status bar ──┘
//! Panel lateral, historial fuzzy y paneles extra entran después (H3-H5).

use ratatui::layout::{Constraint, Layout};
use ratatui::style::{Color, Modifier, Style};
use ratatui::text::{Line, Span};
use ratatui::{DefaultTerminal, Frame};

use crate::app::App;

pub fn init() -> anyhow::Result<DefaultTerminal> {
    crossterm::terminal::enable_raw_mode()?;
    crossterm::execute!(
        std::io::stdout(),
        crossterm::terminal::EnterAlternateScreen,
        crossterm::event::EnableMouseCapture
    )?;
    let terminal = ratatui::init();
    Ok(terminal)
}

pub fn restore() -> anyhow::Result<()> {
    crossterm::execute!(
        std::io::stdout(),
        crossterm::event::DisableMouseCapture,
        crossterm::terminal::LeaveAlternateScreen
    )?;
    crossterm::terminal::disable_raw_mode()?;
    ratatui::restore();
    Ok(())
}

pub fn draw(f: &mut Frame, app: &App) {
    let [title_area, log_area, prompt_area, status_area] = Layout::vertical([
        Constraint::Length(1), // title bar propio: dots mac + marca
        Constraint::Min(0),
        Constraint::Length(1),
        Constraint::Length(1),
    ])
    .areas(f.area());

    // Title bar propio: dots tipo mac (clic: cerrar/min/max) + marca.
    // Columnas 1/3/5 son las zonas clickeables (ver app.rs on_click).
    f.render_widget(
        Line::from(vec![
            Span::raw(" "),
            Span::styled("●", Style::new().fg(Color::Red)),
            Span::raw(" "),
            Span::styled("●", Style::new().fg(Color::Yellow)),
            Span::raw(" "),
            Span::styled("●", Style::new().fg(Color::Green)),
            Span::raw("  "),
            Span::styled("maxsh", Style::new().dim()),
        ]),
        title_area,
    );

    // Log con scroll: scroll=0 significa pegado al final (comportamiento
    // natural de consola); PageUp lo sube.
    let height = log_area.height as usize;
    let from_bottom = app.scroll as usize;
    let from_top = app.log.len().saturating_sub(height).saturating_sub(from_bottom);
    f.render_widget(ratatui::widgets::Paragraph::new(app.log.clone()).scroll((from_top as u16, 0)), log_area);

    // Prompt: path azul + marca verde/roja + input + cursor.
    let path = app.ctx.cwd().display().to_string();
    let mark = if app.ctx.last_exit == 0 { "❯" } else { "✖" };
    let prompt_x = path.chars().count() as u16 + 3;
    f.render_widget(
        Line::from(vec![
            Span::styled(path, Style::new().fg(Color::Cyan)),
            Span::raw(" "),
            Span::styled(mark, Style::new().fg(if app.ctx.last_exit == 0 { Color::Green } else { Color::Red })),
            Span::raw(" "),
            Span::raw(&app.input),
        ]),
        prompt_area,
    );
    f.set_cursor_position((prompt_x + app.input.chars().count() as u16, prompt_area.y));

    // Status bar.
    f.render_widget(
        Line::from(vec![
            Span::styled(" NORMAL ", Style::new().bg(Color::Green).fg(Color::Black).add_modifier(Modifier::BOLD)),
            Span::raw("  "),
            Span::styled("↑/↓ historial · PgUp/PgDn scroll · Ctrl+L limpiar · F9 min · F10 max · Ctrl+C salir", Style::new().dim()),
        ]),
        status_area,
    );
}
