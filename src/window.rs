//! Ventana propia: si maxsh es lanzado desde una terminal existente, se
//! relanza en una consola nueva y el padre recibe el prompt de vuelta.
//! Con doble click ya arranca con consola propia y no hace nada.
//! `MAXSH_NO_WINDOW=1` desactiva (para tests con pipes).

#[cfg(windows)]
pub fn open_own_window() {
    use winapi::um::wincon::GetConsoleProcessList;

    if std::env::var_os("MAXSH_NO_WINDOW").is_some() {
        return;
    }

    unsafe {
        // >1 proceso en esta consola = la compartimos con un shell padre.
        let mut list = [0u32; 2];
        let attached = GetConsoleProcessList(list.as_mut_ptr(), 2);
        if attached <= 1 {
            return;
        }

        let Ok(exe) = std::env::current_exe() else { return };
        let Some(exe_str) = exe.to_str() else { return };

        // Preferimos Windows Terminal (nivel 2 del plan visual): ventana
        // moderna con su chrome. Si no existe, conhost clásico vía `start`.
        // `--` evita que wt interprete flags de maxsh. -w new = ventana nueva,
        // así el shell padre queda libre.
        let spawned = std::process::Command::new("wt")
            .args(["-w", "new", "nt", "--", exe_str])
            .spawn()
            .or_else(|_| {
                std::process::Command::new("cmd")
                    .args(["/C", "start", "", exe_str])
                    .spawn()
            });
        if spawned.is_ok() {
            std::process::exit(0);
        }
        // Todo falló: degradamos a ejecutar en la consola actual.
    }
}

#[cfg(not(windows))]
pub fn open_own_window() {}
