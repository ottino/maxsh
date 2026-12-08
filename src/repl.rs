//! Estado del REPL: historial, prompt, builtins y executor.
//!
//! Orden de resolución (maxsh-arquitectura):
//! 1. comando interno (salir, hist, cd)
//! 2. binario en PATH (.exe/.com — spawn directo)
//! 3. PowerShell persistente (builtins de shell, pipes, sintaxis PS)
//! Los plugins WASM entran entre 1 y 2 en H4.

use std::io::{self, Write};
use std::path::PathBuf;
use std::process::Command;

use crate::pwsh::Pwsh;

pub enum Outcome {
    Exit,
    Builtin,
    /// Código de salida del proceso externo (si se pudo obtener).
    External(io::Result<Option<i32>>),
}

pub struct Context {
    pub history: Vec<String>,
    pub last_exit: i32,
    cwd: PathBuf,
    pwsh: Option<Pwsh>,
}

impl Context {
    pub fn new() -> Self {
        let pwsh = match Pwsh::spawn() {
            Ok(p) => Some(p),
            Err(e) => {
                println!("maxsh: aviso: sin fallback PowerShell ({e})");
                None
            }
        };
        Self {
            history: Vec::new(),
            last_exit: 0,
            cwd: std::env::current_dir().unwrap_or_default(),
            pwsh,
        }
    }

    pub fn remember(&mut self, line: &str) {
        // Evita duplicados consecutivos (comodidad de historial).
        if self.history.last().map(|h| h.as_str()) != Some(line) {
            self.history.push(line.to_string());
        }
    }

    pub fn print_prompt(&self, out: &mut impl Write) -> io::Result<()> {
        use crossterm::style::Stylize;
        // TODO(H2): git branch + modo + keybinds.
        let path = self.cwd.display().to_string().blue();
        let mark = if self.last_exit == 0 {
            "❯".green()
        } else {
            "✖".red()
        };
        write!(out, "{path} {mark} ")
    }

    pub fn dispatch(&mut self, line: &str) -> Outcome {
        let mut parts = line.split_whitespace();
        let (cmd, args) = match (parts.next(), parts.collect::<Vec<_>>()) {
            (Some(c), a) => (c, a),
            (None, _) => return Outcome::Builtin,
        };

        match cmd {
            "salir" | "exit" => return Outcome::Exit,
            "hist" => {
                for (i, h) in self.history.iter().enumerate() {
                    println!("{i:>4}  {h}");
                }
                return Outcome::Builtin;
            }
            "cd" => {
                let target = args
                    .first()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| dirs_home());
                if target.is_dir() {
                    self.cwd = target;
                    let _ = std::env::set_current_dir(&self.cwd);
                } else {
                    println!("maxsh: cd: no existe {}", target.display());
                    self.last_exit = 1;
                }
                return Outcome::Builtin;
            }
            _ => {}
        }

        // 2. binario en PATH → spawn directo (salida en vivo, sin capturar).
        if let Some(exe) = find_in_path(cmd) {
            return Outcome::External(
                Command::new(exe)
                    .args(args)
                    .spawn()
                    .and_then(|mut child| child.wait())
                    .map(|status| status.code()),
            );
        }

        // 3. PowerShell persistente.
        self.run_pwsh(line)
    }

    fn run_pwsh(&mut self, line: &str) -> Outcome {
        let Some(pwsh) = self.pwsh.as_mut() else {
            println!("maxsh: comando no encontrado y sin PowerShell disponible");
            self.last_exit = 1;
            return Outcome::External(Ok(Some(1)));
        };

        // Sincroniza el cwd de maxsh hacia la sesión pwsh en cada comando.
        let cwd = self.cwd.display().to_string().replace('\'', "''");
        match pwsh.send(&format!("Set-Location -LiteralPath '{cwd}'; {line}")) {
            Ok(res) => {
                let out = res.output.trim_end();
                if !out.is_empty() {
                    println!("{out}");
                }
                let err = res.stderr.trim_end();
                if !err.is_empty() {
                    println!("{err}");
                }
                self.last_exit = res.exit.unwrap_or(0);
                Outcome::External(Ok(res.exit))
            }
            Err(e) => {
                println!("maxsh: pwsh: {e}");
                self.last_exit = 1;
                Outcome::External(Ok(Some(1)))
            }
        }
    }
}

/// Busca un ejecutable en PATH (estilo `where`). Solo .exe/.com: los
/// .bat/.cmd requieren cmd.exe y caen al fallback PowerShell.
fn find_in_path(cmd: &str) -> Option<PathBuf> {
    if cmd.contains('\\') || cmd.contains('/') {
        let p = PathBuf::from(cmd);
        return if p.is_file() { Some(p) } else { None };
    }
    let path = std::env::var_os("PATH")?;
    for dir in std::env::split_paths(&path) {
        for ext in [".exe", ".com"] {
            let cand = dir.join(format!("{cmd}{ext}"));
            if cand.is_file() {
                return Some(cand);
            }
        }
    }
    None
}

fn dirs_home() -> PathBuf {
    std::env::var_os("USERPROFILE")
        .map(PathBuf::from)
        .unwrap_or_default()
}
