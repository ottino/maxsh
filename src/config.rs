//! Carga de maxsh.toml: configuración de keybinds y alias.
//!
//! Orden de búsqueda: ./maxsh.toml (cwd) pisa ~/.maxsh/maxsh.toml,
//! clave por clave. Un TOML inválido no frena el arranque: se registra
//! el problema (App lo muestra en el log) y ese archivo se ignora.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use serde::Deserialize;

#[derive(Debug, Default, Clone, Deserialize)]
pub struct MaxshConfig {
    /// Acción nombrada -> tecla. Ej: clear = "ctrl+l". Se aplica en 2.2.
    #[serde(default)]
    pub keybinds: BTreeMap<String, String>,

    /// Alias -> comando expandido. Ej: gs = "git status -sb". Se aplica en 2.3.
    #[serde(default)]
    pub alias: BTreeMap<String, String>,
}

impl MaxshConfig {
    /// Carga la config de arranque. Nunca falla: sin archivos -> defaults.
    /// Devuelve (config, problema): el problema es None si todo fue bien.
    pub fn load() -> (Self, Option<String>) {
        let home = home_config_path();
        Self::load_from(home.as_deref(), Path::new("maxsh.toml"))
    }

    /// Variante testeable con rutas explícitas (home, cwd). home = None
    /// significa sin capa home (no hay USERPROFILE).
    /// cwd pisa home clave por clave; un TOML inválido vale como ausente.
    fn load_from(home: Option<&Path>, cwd: &Path) -> (Self, Option<String>) {
        let mut cfg = Self::default();
        let mut problemas: Vec<String> = Vec::new();

        // 1. home: base.
        if let Some(home) = home {
            match read_toml(home) {
                Ok(Some(c)) => cfg = c,
                Ok(None) => {}
                Err(e) => problemas.push(format!("{}: {e}", home.display())),
            }
        }

        // 2. cwd: override seccion por seccion, clave por clave.
        match read_toml(cwd) {
            Ok(Some(c)) => cfg.merge_from(c),
            Ok(None) => {}
            Err(e) => problemas.push(format!("{}: {e}", cwd.display())),
        }

        let problema = if problemas.is_empty() {
            None
        } else {
            Some(problemas.join("; "))
        };
        (cfg, problema)
    }

    /// Merge de secciones: las claves del otro config pisan las propias.
    /// Solo se pisan las claves presentes: lo demas queda de home.
    fn merge_from(&mut self, other: Self) {
        for (k, v) in other.keybinds {
            self.keybinds.insert(k, v);
        }
        for (k, v) in other.alias {
            self.alias.insert(k, v);
        }
    }
}

/// ~/.maxsh/maxsh.toml. Windows primero: si no hay USERPROFILE se omite
/// la capa home (evita resolver relativo al cwd).
fn home_config_path() -> Option<PathBuf> {
    std::env::var_os("USERPROFILE").map(|p| PathBuf::from(p).join(".maxsh").join("maxsh.toml"))
}

/// Lee y parsea un TOML. Ok(None) = archivo ausente (no bloquea el
/// arranque). Err = problema real de lectura o TOML inválido.
fn read_toml(path: &Path) -> anyhow::Result<Option<MaxshConfig>> {
    let text = match std::fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(None),
        Err(e) => return Err(anyhow::anyhow!("no se pudo leer: {e}")),
    };
    let cfg: MaxshConfig = toml::from_str(&text)
        .map_err(|e| anyhow::anyhow!("TOML inválido: {e}"))?;
    Ok(Some(cfg))
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// Dir temporal único por test; se limpia best-effort al crear.
    fn temp_dir(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir()
            .join(format!("maxsh-config-{}-{tag}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("crear dir temporal");
        dir
    }

    #[test]
    fn parsea_toml_valido_con_keybinds_y_alias() {
        let dir = temp_dir("valido");
        let home = dir.join("home.toml");
        fs::write(&home, "[keybinds]\nclear = \"ctrl+l\"\n\n[alias]\ngs = \"git status -sb\"\n").expect("escribir toml");
        let cwd = dir.join("no-existe.toml");

        let (cfg, problema) = MaxshConfig::load_from(Some(&home), &cwd);

        assert_eq!(cfg.keybinds.get("clear").map(String::as_str), Some("ctrl+l"));
        assert_eq!(cfg.alias.get("gs").map(String::as_str), Some("git status -sb"));
        assert!(problema.is_none());
    }

    #[test]
    fn cwd_pisa_home_clave_por_clave() {
        let dir = temp_dir("merge");
        let home = dir.join("home.toml");
        fs::write(&home, "[keybinds]\nclear = \"ctrl+l\"\nexit = \"ctrl+c\"\n\n[alias]\ngs = \"git status\"").expect("escribir home");
        let cwd = dir.join("cwd.toml");
        fs::write(&cwd, "[keybinds]\nclear = \"alt+k\"\n\n[alias]\ngs = \"git status -sb\"\nll = \"ls -la\"").expect("escribir cwd");

        let (cfg, problema) = MaxshConfig::load_from(Some(&home), &cwd);

        // Pisadas por cwd.
        assert_eq!(cfg.keybinds.get("clear").map(String::as_str), Some("alt+k"));
        assert_eq!(cfg.alias.get("gs").map(String::as_str), Some("git status -sb"));
        // Conservadas de home.
        assert_eq!(cfg.keybinds.get("exit").map(String::as_str), Some("ctrl+c"));
        // Agregada por cwd.
        assert_eq!(cfg.alias.get("ll").map(String::as_str), Some("ls -la"));
        assert!(problema.is_none());
    }

    #[test]
    fn archivos_ausentes_devuelven_defaults() {
        let dir = temp_dir("ausente");
        let (cfg, problema) = MaxshConfig::load_from(Some(&dir.join("a.toml")), &dir.join("b.toml"));

        assert!(cfg.keybinds.is_empty());
        assert!(cfg.alias.is_empty());
        assert!(problema.is_none());
    }

    #[test]
    fn toml_invalido_degrada_a_defaults_con_problema() {
        let dir = temp_dir("inválido");
        let home = dir.join("home.toml");
        fs::write(&home, "[keybinds]\nclear = \"ctrl+l\"\n").expect("escribir home");
        let cwd = dir.join("cwd.toml");
        fs::write(&cwd, "[[[ no es toml").expect("escribir cwd roto");

        // El TOML inválido se ignora pero home aporta: no tira defaults de todo.
        let (cfg, problema) = MaxshConfig::load_from(Some(&home), &cwd);

        assert_eq!(cfg.keybinds.get("clear").map(String::as_str), Some("ctrl+l"));
        let problema = problema.expect("debe reportar problema");
        assert!(problema.contains("TOML inválido"), "problema: {problema}");
    }
}

