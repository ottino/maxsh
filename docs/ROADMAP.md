# maxsh — Roadmap priorizado

Consola personal para Windows. Rust + ratatui + IA + plugins WASM.
Este checklist guía el avance: **trabajá siempre en orden de prioridad
dentro de la fase activa**. Las tareas tienen tamaño estimado:
S = 15-30 min · M = 1-2 h · L = media jornada.

Marca con `[x]` al completar. Cada tarea completada = un commit.

---

## Fase 0-1 — Fundaciones ✅ COMPLETAS

- [x] Esqueleto del proyecto, estructura, `.opencode` con agentes/skills
- [x] H0: REPL que ejecuta binarios del PATH, historial, cd/hist
- [x] H1: executor con orden interno → PATH → pwsh persistente
- [x] H2-base: TUI full-screen ratatui (log scroll, prompt, status bar)
- [x] Title bar propia con dots mac (clic cerrar/min/max)
- [x] Lanzamiento en ventana propia de Windows Terminal (focus mode)

## Fase 2 — Smart layer (ACTIVA)

Prioridad: lo que se siente en cada minuto de uso.

- [ ] **2.1** (M) Config `maxsh.toml`: carga + estructura `[keybinds]` y `[alias]`
- [ ] **2.2** (M) Sistema de keybinds: acciones nombradas ← teclas de config
- [ ] **2.3** (S) Alias: mapeo pre-executor (`gs` → `git status -sb`)
- [ ] **2.4** (M) Autocompletado fuzzy del historial: ghost text gris + Tab acepta
- [ ] **2.5** (S) `Ctrl+F`: búsqueda fuzzy en el historial
- [ ] **2.6** (S) Prompt con git branch + estado (limpio/adelante/atrás)
- [ ] **2.7** (S) Atajos de ejemplo en `maxsh.toml` de fábrica + documentarlos

## Fase 3 — IA (siguiente)

Prioridad: el diferencial. Ghost text sin bloquear input.

- [ ] **3.1** (S) Config de API IA en `maxsh.toml` (`[ia]`, key por env var)
- [ ] **3.2** (M) Cliente HTTP async: sugerencia mientras tecleás (thread + mpsc)
- [ ] **3.3** (M) Ghost text IA en el prompt con timeout corto + cancelación al teclear
- [ ] **3.4** (S) `Ctrl+E`: explicar último comando o salida de error
- [ ] **3.5** (M) Fix mode: comando falla → IA propone corrección → confirmar con Enter
- [ ] **3.6** (M) Seguridad IA: confirmación obligatoria si el comando borra/
      escribe fuera del cwd/toca red (regla de arquitectura nro 4)

## Fase 4 — Plugins WASM

- [ ] **4.1** (L) Plugin host con `extism`: carga de `plugins/*.wasm` con manifest
- [ ] **4.2** (M) ABI mínima: comando registrado, stdin/stdout JSON
- [ ] **4.3** (S) Orden de resolución: interno → plugin → PATH → pwsh
- [ ] **4.4** (M) Primer plugin propio (a definir: deploy/logs/backups)

## Fase 5 — UI nivel pro

- [ ] **5.1** (M) Panel lateral colapsable: historial reciente + plugins cargados
- [ ] **5.2** (L) Sesiones múltiples con pestañas verticales (panel propio)
- [ ] **5.3** (M) Theme centralizado `src/ui/theme.rs` + 2-3 paletas elegibles
- [ ] **5.4** (S) Icono propio de maxsh para la ventana
- [ ] **5.5** (M) Salida en streaming (líneas aparecen mientras corre el comando)

## Backlog (post H5, re-evaluar)

- [ ] GUI propia con egui/winit (estilo Warp) — re-evaluar tras usar la TUI
- [ ] stdin interactivo para comandos (git commit con editor)
- [ ] Perfil WT auto-instalable (`maxsh --install`)
- [ ] Publicar dominio (maxsh.io / maxsh.app disponibles)

---

## Cómo trabajar con poco tiempo

1. Abrí esta lista, elegí la **primer tarea sin marcar**.
2. Si tenés 30 min: elegí una **S**. Si una tarde: una **M**.
3. Abrí opencode en `C:\desarrollo\maxsh` y decile qué tarea hacés —
   los agentes (`dev-maxsh`, `ux-maxsh`, `ideas-maxsh`, `arquitecto-maxsh`)
   están en `.opencode/agents/`.
4. Al terminar: commit + marcar `[x]` en esta lista.
