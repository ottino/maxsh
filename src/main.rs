//! maxsh — H0: REPL mínimo.
//!
//! Lee líneas, ejecuta binarios del PATH, mantiene historial en memoria.
//! Próximo paso (H1): executor con orden interno → plugin → PATH → pwsh.

use std::io::{self, Write};

mod pwsh;
mod repl;
mod window;

fn main() -> anyhow::Result<()> {
    window::open_own_window();

    // TODO(H0+): migrar input a crossterm raw mode con keybinds propias.
    let mut ctx = repl::Context::new();
    let stdin = io::stdin();
    let mut out = io::stdout();

    println!("maxsh v0.1.0 — Ctrl+C o 'salir' para terminar");

    loop {
        ctx.print_prompt(&mut out)?;
        out.flush()?;

        let mut line = String::new();
        if stdin.read_line(&mut line)? == 0 {
            // EOF (Ctrl+Z + Enter en Windows): terminar limpio.
            break;
        }
        let line = line.trim();
        if line.is_empty() {
            continue;
        }

        ctx.remember(line);

        match ctx.dispatch(line) {
            repl::Outcome::Exit => break,
            repl::Outcome::Builtin => {}
            repl::Outcome::External(status) => match status {
                Ok(code) => {
                    if let Some(code) = code {
                        ctx.last_exit = code;
                    }
                }
                Err(e) => {
                    // Binario no encontrado u otro error de spawn.
                    println!("maxsh: {e}");
                    ctx.last_exit = 1;
                }
            },
        }
    }

    Ok(())
}
