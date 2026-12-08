//! Proceso PowerShell persistente (fallback del executor).
//!
//! Regla de arquitectura (maxsh-arquitectura): UN solo proceso, arrancado al
//! inicio, comandos vía stdin. Nunca `powershell -Command` por comando.

use anyhow::{anyhow, Context as _};
use std::io::{BufRead, BufReader, Write};
use std::process::{Child, ChildStdin, ChildStdout, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::thread;

const ARGS: [&str; 6] = [
    "-NoProfile",
    "-NonInteractive",
    "-ExecutionPolicy",
    "Bypass",
    "-Command",
    "-",
];

pub struct PwshResult {
    /// Salida estándar del comando (sin el marcador de fin).
    pub output: String,
    /// Salida de error acumulada durante el comando.
    pub stderr: String,
    /// Código de salida del último comando nativo (`$LASTEXITCODE`).
    pub exit: Option<i32>,
}

pub struct Pwsh {
    child: Child,
    stdin: ChildStdin,
    stdout: BufReader<ChildStdout>,
    stderr_buf: Arc<Mutex<String>>,
    seq: u64,
}

impl Pwsh {
    /// Arranca el proceso persistente. Prefiere pwsh 7; cae a Windows
    /// PowerShell 5.1 si no existe.
    pub fn spawn() -> anyhow::Result<Self> {
        let build = |exe: &str| {
            let mut c = Command::new(exe);
            c.args(ARGS)
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped());
            c
        };

        let mut child = build("pwsh")
            .spawn()
            .or_else(|_| build("powershell").spawn())
            .context("no se pudo iniciar PowerShell")?;

        let stdin = child.stdin.take().ok_or_else(|| anyhow!("sin stdin"))?;
        let stdout = child.stdout.take().ok_or_else(|| anyhow!("sin stdout"))?;
        let stderr = child.stderr.take().ok_or_else(|| anyhow!("sin stderr"))?;

        // Drena stderr en un hilo aparte: si un comando escribe mucho en
        // stderr y nobody lo lee, el pipe se llena y todo se cuelga.
        let stderr_buf = Arc::new(Mutex::new(String::new()));
        {
            let tail = stderr_buf.clone();
            thread::spawn(move || {
                let mut reader = BufReader::new(stderr);
                loop {
                    let mut line = String::new();
                    match reader.read_line(&mut line) {
                        Ok(0) | Err(_) => break,
                        Ok(_) => tail
                            .lock()
                            .unwrap_or_else(|p| p.into_inner())
                            .push_str(&line),
                    }
                }
            });
        }

        Ok(Self {
            child,
            stdin,
            stdout: BufReader::new(stdout),
            stderr_buf,
            seq: 0,
        })
    }

    /// Ejecuta un comando en la sesión persistente y espera su salida.
    pub fn send(&mut self, command: &str) -> anyhow::Result<PwshResult> {
        self.seq += 1;
        let marker = format!("__MAXSH_END_{}_", self.seq);

        self.stdin.write_all(command.as_bytes())?;
        self.stdin.write_all(b"\n")?;
        self.stdin
            .write_all(format!("Write-Output ('{marker}' + $LASTEXITCODE)\n").as_bytes())?;
        self.stdin.flush()?;

        let mut output = String::new();
        loop {
            let mut line = String::new();
            let n = self.stdout.read_line(&mut line)?;
            if n == 0 {
                return Err(anyhow!("PowerShell cerró la sesión inesperadamente"));
            }
            let trimmed = line.trim_end_matches(['\r', '\n']);
            if let Some(code) = trimmed.strip_prefix(&marker) {
                return Ok(PwshResult {
                    output,
                    stderr: std::mem::take(
                        &mut *self
                            .stderr_buf
                            .lock()
                            .unwrap_or_else(|p| p.into_inner()),
                    ),
                    exit: code.trim().parse::<i32>().ok(),
                });
            }
            output.push_str(&line);
        }
    }
}

impl Drop for Pwsh {
    fn drop(&mut self) {
        // Al salir de maxsh no dejamos procesos huérfanos.
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}
