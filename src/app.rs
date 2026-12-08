//! App TUI: estado de la interfaz + loop de eventos.

use std::time::Duration;

use ratatui::style::{Color, Style};
use ratatui::text::{Line, Span};
use ratatui::DefaultTerminal;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};

use crate::repl::Context;
use crate::ui;

pub struct App {
    pub ctx: Context,
    /// Log de la sesión (líneas ratatui, estilizadas).
    pub log: Vec<Line<'static>>,
    pub input: String,
    /// Offset de scroll desde el final (0 = pegado al final).
    pub scroll: u16,
    exit: bool,
    /// Índice en el historial mientras navegás con ↑/↓. None = editando.
    hist_idx: Option<usize>,
}

impl App {
    pub fn new() -> Self {
        Self {
            ctx: Context::new(),
            log: Vec::new(),
            input: String::new(),
            scroll: 0,
            exit: false,
            hist_idx: None,
        }
    }

    pub fn run(mut self, terminal: &mut DefaultTerminal) -> anyhow::Result<()> {
        self.push_dim("maxsh v0.1.0 · TUI · Ctrl+C para salir");
        loop {
            terminal.draw(|frame| ui::draw(frame, &self))?;

            if !event::poll(Duration::from_millis(100))? {
                continue;
            }
            match event::read()? {
                Event::Key(k) if k.kind == KeyEventKind::Press => self.on_key(k),
                Event::Mouse(m) => self.on_mouse(m),
                _ => {}
            }
            if self.exit {
                return Ok(());
            }
        }
    }

    fn on_key(&mut self, k: crossterm::event::KeyEvent) {
        if k.modifiers.contains(KeyModifiers::CONTROL) {
            match k.code {
                KeyCode::Char('c') => {
                    if self.input.is_empty() {
                        self.exit = true;
                    } else {
                        self.input.clear();
                        self.hist_idx = None;
                    }
                    return;
                }
                KeyCode::Char('l') => {
                    self.log.clear();
                    self.scroll = 0;
                    return;
                }
                _ => {}
            }
        }

        match k.code {
            KeyCode::Enter => self.submit(),
            KeyCode::Backspace => {
                self.input.pop();
                self.hist_idx = None;
            }
            KeyCode::Up => self.hist_prev(),
            KeyCode::Down => self.hist_next(),
            KeyCode::PageUp => self.scroll = self.scroll.saturating_add(5),
            KeyCode::PageDown => self.scroll = self.scroll.saturating_sub(5),
            KeyCode::F(9) => crate::window::minimize_window(),
            KeyCode::F(10) => crate::window::toggle_maximize_window(),
            KeyCode::Home => self.scroll = u16::MAX,
            KeyCode::End => self.scroll = 0,
            KeyCode::Char(c) => {
                self.input.push(c);
                self.hist_idx = None;
            }
            _ => {}
        }
    }

    fn submit(&mut self) {
        let line = self.input.trim().to_string();
        self.input.clear();
        self.hist_idx = None;
        self.scroll = 0;
        if line.is_empty() {
            return;
        }

        self.push_cmd(&line);
        self.ctx.remember(&line);

        if line == "salir" || line == "exit" {
            self.exit = true;
            return;
        }

        match self.ctx.run(&line) {
            Ok(out) => {
                for l in out.lines {
                    self.push_plain(&l);
                }
                if out.exit != 0 {
                    self.push_dim(&format!("✖ exit {}", out.exit));
                }
            }
            Err(e) => self.push_err(&e.to_string()),
        }
    }

    fn on_mouse(&mut self, m: crossterm::event::MouseEvent) {
        use crossterm::event::{MouseButton, MouseEventKind};
        if m.kind != MouseEventKind::Down(MouseButton::Left) {
            return;
        }
        // Title bar propio (ui.rs): fila 0, dots en columnas 1/3/5.
        if m.row == 0 {
            match m.column {
                1 => self.exit = true,                        // rojo
                3 => crate::window::minimize_window(),        // amarillo
                5 => crate::window::toggle_maximize_window(), // verde
                _ => {}
            }
        }
    }

    fn hist_prev(&mut self) {
        if self.ctx.history.is_empty() {
            return;
        }
        let idx = match self.hist_idx {
            None => self.ctx.history.len() - 1,
            Some(i) if i == 0 => return,
            Some(i) => i - 1,
        };
        self.hist_idx = Some(idx);
        self.input = self.ctx.history[idx].clone();
    }

    fn hist_next(&mut self) {
        match self.hist_idx {
            None => {}
            Some(i) => {
                if i + 1 >= self.ctx.history.len() {
                    self.hist_idx = None;
                    self.input.clear();
                } else {
                    self.hist_idx = Some(i + 1);
                    self.input = self.ctx.history[i + 1].clone();
                }
            }
        }
    }

    fn push_cmd(&mut self, line: &str) {
        self.log.push(Line::from(vec![
            Span::styled("❯ ", Style::new().fg(Color::Green)),
            Span::raw(line.to_string()),
        ]));
        self.scroll = 0;
    }

    fn push_plain(&mut self, line: &str) {
        self.log.push(Line::raw(line.to_string()));
        self.scroll = 0;
    }

    fn push_err(&mut self, line: &str) {
        self.log
            .push(Line::styled(line.to_string(), Style::new().fg(Color::Red)));
        self.scroll = 0;
    }

    fn push_dim(&mut self, line: &str) {
        self.log
            .push(Line::styled(line.to_string(), Style::new().dim()));
        self.scroll = 0;
    }
}
