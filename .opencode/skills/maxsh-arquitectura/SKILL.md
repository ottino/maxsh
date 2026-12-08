---
description: Decisiones de arquitectura y convenciones de maxsh. Cargar SIEMPRE antes de escribir código del proyecto.
---

# maxsh — arquitectura

Consola personal para Windows, escrita en Rust. Rápida, con atajos propios,
sugerencias de IA y plugins WASM.

## Identidad

- **Nombre del proyecto:** maxsh
- **Binario:** `maxsh`
- **Lenguaje:** Rust (edición 2024 o la última estable)
- **Dominio disponible si hace falta:** maxsh.io, maxsh.app (maxsh.com/.dev ocupados)

## Stack decidido

| Capa | Crate |
|---|---|
| Input raw / eventos de teclado | `crossterm` |
| UI (prompt, paneles, status bar) | `ratatui` |
| HTTP para API de IA | `reqwest` (con `tokio` runtime) |
| Plugins | WASM vía `extism` (o `wasmtime` directo si extism limita) |
| Errores | `thiserror` en lib, `anyhow` solo en binario |
| Serialización config | `serde` + `toml` |

Prohibido: `unwrap()`/`expect()` fuera de tests y código que prueba invariantes
en arranque.

## Arquitectura de capas (de arriba a abajo)

```
1. UI (ratatui)            → render puro, no decide nada
2. Keybind layer           → config TOML → acciones. Cero atajos hardcodeados
3. Smart layer             → alias propios, sugerencias IA (async, ghost text),
                             explain/fix
4. Plugin host (WASM)      → herramientas propias sandboxeadas
5. Executor                → resolución: interno → plugin → binario PATH → pwsh
6. Proceso pwsh persistente → fallback para sintaxis de shell (pipes, $vars)
```

## Decisiones no negociables

1. **El input nunca se bloquea.** Toda IO (red, procesos, plugins) corre en
   threads/canales (`mpsc`) distintos del loop de input. Sugerencia IA llega
   como evento, se pinta como ghost text gris, `Tab` la acepta.
2. **Un solo proceso pwsh persistente**, arrancado al inicio (con perfil
   deshabilitado: `-NoProfile`). Comandos via stdin/stdout del proceso. Nunca
   `pwsh -Command` por cada comando.
3. **Orden de resolución del executor** (fijo):
   `comando interno → plugin WASM → binario en PATH → pwsh persistente`.
4. **Comandos de IA con confirmación.** Todo comando generado o corregido por
   IA que borre, mueva, escriba fuera del cwd o toque red pide confirmación
   explícita antes de ejecutar.
5. **Plugins WASM sandboxeados.** No acceden al filesystem host directo; toda
   capacidad la expone el plugin host. Descubiertos en `plugins/` del proyecto
   o `~/.maxsh/plugins/`.
6. **Atajos 100% configurables** en `maxsh.toml` (`[keybinds]`). El código no
   conoce atajos fijos, solo acciones nombradas.
7. **Windows primero.** No abstraer multiplataforma hasta que exista necesidad
   real.
8. **Ruta visual por niveles** (decidido 2026-12-08): Nivel 1 = TUI full-screen
   ratatui (interior 100% propio), Nivel 2 = lanzamiento en ventana propia de
   Windows Terminal con perfil custom a futuro. La GUI 100% propia (egui/
   winit, estilo Warp) queda **pospuesta** y se re-evalúa después de H5.
   El executor y el smart layer no dependen de esta decisión.

## Estructura del repo

```
maxsh/
├── src/            → código Rust (módulos: ui, keybinds, smart, plugins, executor, pwsh)
├── tests/          → tests de integración
├── bin/            → binarios compilados (gitignore en el futuro, si molesta)
├── plugins/        → plugins WASM propios + manifests
├── docs/           → diseño, decisiones adicionales
└── .opencode/      → agentes y skills del proyecto
```

## Roadmap de hitos

1. **H0 — Esqueleto**: REPL que lee input con crossterm, ejecuta binarios del
   PATH, historial en memoria. Sin pwsh.
2. **H1 — Executor completo**: resolución interna→plugin→PATH→pwsh persistente.
3. **H2 — Smart layer**: alias TOML, keybinds configurables.
4. **H3 — IA**: sugerencias ghost text async, explain, fix. API confiable +
   timeout corto + cancelación al teclear.
5. **H4 — Plugins WASM**: host extism, manifest, primer plugin propio.
6. **H5 — UI ratatui**: paneles, historial fuzzy, status bar.

## Convenciones de código

- Módulos por capa, no por archivo: `src/executor/mod.rs`, `src/smart/ia.rs`...
- Comentarios y commits en español; identificadores en inglés.
- Tests junto al código (unit) + `tests/` (integración).
- Cada decisión nueva de diseño se agrega a este skill, no queda solo en chat.
