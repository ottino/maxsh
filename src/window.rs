//! Ventana propia: si maxsh es lanzado desde una terminal existente, se
//! relanza en una consola nueva y el padre recibe el prompt de vuelta.
//! Con doble click ya arranca con consola propia y no hace nada.
//! `MAXSH_NO_WINDOW=1` desactiva (para tests con pipes).

#[cfg(windows)]
fn find_maxsh_window() -> winapi::shared::windef::HWND {
    use winapi::um::winuser::FindWindowW;
    // La ventana de WT que aloja maxsh tiene título "maxsh" (perfil con
    // suppressApplicationTitle). Suficiente para v1; si hay varias ventanas
    // de maxsh, toma la primera.
    let title: Vec<u16> = "maxsh".encode_utf16().chain(std::iter::once(0)).collect();
    unsafe { FindWindowW(std::ptr::null(), title.as_ptr()) }
}

/// Minimiza la ventana de la terminal que aloja a maxsh.
#[cfg(windows)]
pub fn minimize_window() {
    use winapi::um::winuser::{ShowWindow, SW_MINIMIZE};
    unsafe {
        let hwnd = find_maxsh_window();
        if !hwnd.is_null() {
            ShowWindow(hwnd, SW_MINIMIZE);
        }
    }
}

/// Maximiza o restaura la ventana de la terminal que aloja a maxsh.
#[cfg(windows)]
pub fn toggle_maximize_window() {
    use winapi::um::winuser::{IsZoomed, ShowWindow, SW_MAXIMIZE, SW_RESTORE};
    unsafe {
        let hwnd = find_maxsh_window();
        if hwnd.is_null() {
            return;
        }
        if IsZoomed(hwnd) != 0 {
            ShowWindow(hwnd, SW_RESTORE);
        } else {
            ShowWindow(hwnd, SW_MAXIMIZE);
        }
    }
}

#[cfg(not(windows))]
pub fn minimize_window() {}
#[cfg(not(windows))]
pub fn toggle_maximize_window() {}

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

        // Nivel 2 del plan visual: ventana nueva de Windows Terminal con el
        // perfil "maxsh" (focus mode: sin pestañas ni title bar). Fallbacks:
        // wt con tab genérico → conhost clásico.
        // -d mantiene el directorio actual; MAXSH_NO_WINDOW opta fuera.
        let cwd = std::env::current_dir().ok();
        let spawned = {
            let mut args: Vec<String> = vec![
                "-w".into(),
                "new".into(),
                "-f".into(), // focus mode: sin pestañas ni title bar
                "-p".into(),
                "maxsh".into(),
            ];
            if let Some(c) = &cwd {
                args.push("-d".into());
                args.push(c.to_string_lossy().into_owned());
            }
            std::process::Command::new("wt").args(&args).spawn()
        }
        .or_else(|_| {
            let exe = std::env::current_exe()?;
            std::process::Command::new("wt")
                .args(["-w", "new", "nt", "--", exe.to_string_lossy().as_ref()])
                .spawn()
        })
        .or_else(|_| {
            let exe = std::env::current_exe()?;
            std::process::Command::new("cmd")
                .args(["/C", "start", "", exe.to_string_lossy().as_ref()])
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
