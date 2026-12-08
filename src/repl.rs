//! Estado del executor: builtins, binarios PATH y pwsh persistente.
//!
//! Orden de resolución (maxsh-arquitectura):
//! 1. comando interno (hist, cd) — `salir` lo maneja el App TUI
//! 2. binario en PATH (.exe/.com — spawn con salida capturada)
//! 3. PowerShell persistente (builtins de shell, pipes, sintaxis PS)
//! Los plugins WASM entran entre 1 y 2 en H4.

use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::thread;

use crate::pwsh::Pwsh;

/// Resultado de ejecutar un comando: líneas para el log de la TUI.
pub struct ExecOut {
    pub lines: Vec<String>,
    pub exit: i32,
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
                eprintln!("maxsh: aviso: sin fallback PowerShell ({e})");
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

    pub fn cwd(&self) -> &Path {
        &self.cwd
    }

    pub fn remember(&mut self, line: &str) {
        // Evita duplicados consecutivos (comodidad de historial).
        if self.history.last().map(|h| h.as_str()) != Some(line) {
            self.history.push(line.to_string());
        }
    }

    /// Ejecuta una línea. Devuelve líneas de log + código de salida.
    /// Nunca imprime directo: la TUI pinta.
    pub fn run(&mut self, line: &str) -> anyhow::Result<ExecOut> {
        let mut parts = line.split_whitespace();
        let (cmd, args) = match (parts.next(), parts.collect::<Vec<_>>()) {
            (Some(c), a) => (c, a),
            (None, _) => {
                return Ok(ExecOut { lines: vec![], exit: 0 });
            }
        };

        match cmd {
            "hist" => {
                let lines = self
                    .history
                    .iter()
                    .enumerate()
                    .map(|(i, h)| format!("{i:>4}  {h}"))
                    .collect();
                return Ok(ExecOut { lines, exit: 0 });
            }
            "cd" => {
                let target = args
                    .first()
                    .map(PathBuf::from)
                    .unwrap_or_else(|| dirs_home());
                if target.is_dir() {
                    self.cwd = target;
                    let _ = std::env::set_current_dir(&self.cwd);
                    return Ok(ExecOut { lines: vec![], exit: 0 });
                }
                return Ok(ExecOut {
                    lines: vec![format!("cd: no existe {}", target.display())],
                    exit: 1,
                });
            }
            _ => {}
        }

        // 2. binario en PATH → spawn con captura.
        if let Some(exe) = find_in_path(cmd) {
            return run_exe(exe, &args);
        }

        // 3. PowerShell persistente.
        self.run_pwsh(line)
    }

    fn run_pwsh(&mut self, line: &str) -> anyhow::Result<ExecOut> {
        let Some(pwsh) = self.pwsh.as_mut() else {
            return Ok(ExecOut {
                lines: vec!["comando no encontrado y sin PowerShell disponible".into()],
                exit: 1,
            });
        };

        // Sincroniza el cwd de maxsh hacia la sesión pwsh en cada comando.
        let cwd = self.cwd.display().to_string().replace('\'', "''");
        match pwsh.send(&format!("Set-Location -LiteralPath '{cwd}'; {line}")) {
            Ok(res) => {
                let mut lines = Vec::new();
                let out = res.output.trim_end();
                if !out.is_empty() {
                    lines.extend(out.lines().map(str::to_string));
                }
                let err = res.stderr.trim_end();
                if !err.is_empty() {
                    lines.extend(err.lines().map(|l| format!("✖ {l}")));
                }
                self.last_exit = res.exit.unwrap_or(0);
                Ok(ExecOut { lines, exit: self.last_exit })
            }
            Err(e) => Ok(ExecOut {
                lines: vec![format!("pwsh: {e}")],
                exit: 1,
            }),
        }
    }
}

/// Ejecuta un .exe capturando stdout/stderr (la TUI redibuja todo: no
/// podemos dejar que escriba directo a la consola).
fn run_exe(exe: PathBuf, args: &[&str]) -> anyhow::Result<ExecOut> {
    let mut child = Command::new(exe)
        .args(args)
        .stdin(Stdio::null()) // TODO(H3+): pasar stdin real para comandos interactivos
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;

    let stderr = child.stderr.take();
    let stdout = child.stdout.take();

    // stderr se drena en hilo aparte: si el hijo escribe mucho y nobody lo
    // lee, el pipe se llena y todo se cuelga.
    let stderr_lines = stderr
        .map(|s| {
            thread::spawn(move || {
                BufReader::new(s)
                    .lines()
                    .map_while(Result::ok)
                    .collect::<Vec<_>>()
            })
            .join()
            .unwrap_or_default()
        })
        .unwrap_or_default();

    let stdout_lines = stdout
        .map(|s| {
            BufReader::new(s)
                .lines()
                .map_while(Result::ok)
                .collect::<Vec<_>>()
        })
        .unwrap_or_default();

    let exit = child.wait()?.code().unwrap_or(0);

    let mut lines = stdout_lines;
    lines.extend(stderr_lines.into_iter().map(|l| format!("✖ {l}")));

    Ok(ExecOut { lines, exit })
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
