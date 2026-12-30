# Qria — Tareas (v0.0.1)

> Backlog ejecutable para construir Qria desde cero.
> Convención: `[ ]` pendiente, `[~]` en curso, `[x]` hecho, `[!]` bloqueado.
> Prioridad: P0 crítica, P1 alta, P2 media.

## v0.0.1 — Cimientos (esta sesión)

### P0 — Proyecto y gobierno
- [x] T001 Crear `~/Qria` con estructura base (`apps/ui`, `apps/broker`, `packages/core`, `docs`, `scripts`).
- [x] T002 Inicializar git en `~/Qria`.
- [x] T003 Crear `.gitignore` (secrets, runtime, caches, logs).
- [x] T004 Crear `README.md` con visión y uso.
- [x] T005 Crear `Plan.md` (visión, arquitectura, fases, seguridad).
- [x] T006 Crear `Tarea.md` (este backlog).

### P0 — Modelo core
- [x] T010 Definir modelo seed en `packages/core/realms.json` (Mac/Arch).
- [x] T011 Definir modelo seed en `packages/core/agents.json` (identidades por dominio).
- [x] T012 Definir modelo seed en `packages/core/rooms.json` (salas + G0s3I + D3lf0s).
- [x] T013 Definir estados permitidos en `packages/core/states.json`.

### P0 — Broker local (mínimo)
- [x] T020 Crear broker Rust `apps/broker/src/main.rs` (stdlib, sin deps).
- [x] T021 Servir UI estática en `127.0.0.1` (puerto configurable, default 4310).
- [x] T022 Endpoint `GET /api/status` (health + versión + uptime).
- [x] T023 Endpoint `GET /api/model` (realms/agents/rooms/states).
- [x] T024 Endpoint `GET /api/presence` (estado inicial: desconocido, sin fingir).
- [x] T025 Escribir estado runtime en `~/Library/Application Support/Qria/` (no vault).
- [x] T026 Log básico en `~/Library/Caches/Qria/` (temporal, limpiable).

### P0 — UI mapa (mínimo útil)
- [x] T030 Crear `apps/ui/index.html` (layout: cabecera, mapa de salas, panel detalle).
- [x] T031 Crear `apps/ui/styles.css` (estética atelier 2D oscura, limpia, responsive).
- [x] T032 Crear `apps/ui/app.js` (fetch /api/model + /api/presence, render salas).
- [x] T033 Mostrar reinos Mac/Arch separados visualmente.
- [x] T034 Mostrar salas: K3N0S/Ap0l0/NabU/Maxasum/G0s3I-Mac/G0s3I-Arch/D3lf0s.
- [x] T035 Mostrar agentes con dominio y estado (badge real).
- [x] T036 Panel de detalle al seleccionar sala/agente.
- [x] T037 Sin acciones destructivas; solo lectura en v0.0.1.

### P0 — CLI
- [x] T040 Crear `scripts/qria` (bash) con `up|down|status|clean|help` (usa binario Rust).
- [x] T041 `qria up`: levanta broker en background, guarda pid en runtime.
- [x] T042 `qria down`: para broker por pid.
- [x] T043 `qria status`: muestra si corre, pid, puerto, health.
- [x] T044 `qria clean`: borra SOLO temporales de `~/Library/Caches/Qria/` (con salida clara).
- [x] T045 `qria clean --state`: opcional, solo con confirmación explícita (no por defecto).

### P1 — Documentación técnica
- [x] T050 Crear `docs/ARCHITECTURE.md` (capas, fronteras, modelo).
- [x] T051 Documentar contrato de presencia/estados.
- [x] T052 Documentar regla de no-secretos/no-vault-runtime.

### P1 — Verificación v0.0.1
- [x] T060 `cargo check` y `cargo build --release` pasan (broker Rust stdlib).
- [x] T061 `./scripts/qria up` levanta y responde `/api/status`.
- [x] T062 UI carga y muestra salas/agentes (`/`, `/api/model`, `/api/presence` OK).
- [x] T063 `./scripts/qria clean` borra temporales y no toca estado.
- [ ] T064 `git status` limpio/entendible, commit inicial preparado (solo si Maxasum lo pide).

## v0.1.0 — MVP operativo (siguiente)
- [ ] T100 Definir esquema frontmatter oficial (room/agent/mission/session/decision).
- [ ] T101 Crear carpeta `###/Qria/` en vault (solo si Maxasum confirma).
- [ ] T102 Exportador de actas markdown desde broker/UI.
- [ ] T103 Endpoint de eventos/sesión (append-only local).
- [ ] T104 Token local para API mutante.
- [ ] T105 Tests básicos de modelo/validación.

## v0.2.0 — Mac real
- [ ] T200 Adaptador OpenCode local (listar sesiones/agentes).
- [ ] T201 Mapear sala->sesión real.
- [ ] T202 Chat/acción mínima en sala K3N0S.
- [ ] T203 G0s3I-Mac: convocatoria y vista de síntesis.
- [ ] T204 Confirmaciones UI para acciones con efecto.

## v0.3.0 — Arch (K3n0s-OS)
- [ ] T300 Adaptador SSH (127.0.0.1:<SSH_PORT>) read-only primero.
- [ ] T301 Descubrir agentes/sesiones en Arch.
- [ ] T302 Presencia Arch real en UI.
- [ ] T303 G0s3I-Arch.

## v0.4.0 — D3lf0s
- [ ] T400 Modelo de sala de coordinación cross-realm.
- [ ] T401 Enrutado por dominio con trazabilidad.
- [ ] T402 Acta conjunta D3lf0s (vault export).
- [ ] T403 Reglas de confirmación para cruce Mac<->Arch.

## v0.5.0 — Identidad visual
- [ ] T500 Sistema de iconos/sigils por agente.
- [ ] T501 Assets isométricos Blender (salas base).
- [ ] T502 Modo ceremonia opcional (TD/OBS) desacoplado.

## Notas operativas
- No fingir estados. Si no hay señal: `desconocido`.
- No meter secretos en vault ni en git.
- Cada acción con efecto real pide confirmación explícita.
- Temporales siempre en `~/Library/Caches/Qria/`.
