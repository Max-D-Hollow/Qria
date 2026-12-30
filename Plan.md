# Qria — Plan de desarrollo

> Proyecto: **Qria** (Curia). Amo/Master: **Maxasum D.Hollow**.
> Fecha base: 2026-12-29. Versión inicial: v0.0.1.

## 1. Visión
Qria es una oficina/taller virtual local para interactuar con agentes como presencia en salas.
No es un juego ni una maqueta: es un **panel de control con metáfora espacial**.

Objetivo: ver y operar con claridad quién está dónde (Mac/Arch), en qué sala, con qué estado real, y conservar conocimiento durable.

## 2. Reinos y salas
### Reinos (dominios de ejecución)
- **Mac**: agentes locales (K3N0S-mac, Ap0l0-mac, NabU-mac).
- **Arch**: agentes en K3n0s-OS vía SSH `127.0.0.1:<SSH_PORT>` (K3N0S-arch, etc.). Dominio separado.

### Salas
- `k3n0s` — sala de K3N0S (por reino)
- `ap0l0` — sala de Ap0l0 (por reino)
- `nabu` — sala de NabU (por reino)
- `maxasum` — sala privada de Maxasum (acceso total)
- `g0s3i-mac` — cónclave Mac (K3N0S+Ap0l0+NabU+Maxasum)
- `g0s3i-arch` — cónclave Arch
- `d3lf0s` — sala de coordinación conjunta (Mac + Arch). **Coordina, no unifica permisos**.

Regla: toda acción que cruza frontera Mac<->Arch requiere intención explícita, contexto mínimo y registro.

## 3. Principios de arquitectura (fijados por cónclave)
- **Obsidian vault = memoria durable** (markdown+frontmatter): manifiestos, actas, decisiones, misiones, perfiles. Nunca secretos, nunca estado efímero/runtime.
- **Estado vivo = runtime local** fuera del vault (JSON/SQLite en `~/Library/Application Support/Qria/`).
- **Temporales = caches borrables** (`~/Library/Caches/Qria/`, limpiable con `qria clean`).
- **UI local primero**: bind `127.0.0.1`, sin exposición remota. Token local si se añade API mutante.
- **Presencia/estados solo reales**: `offline|disponible|pensando|trabajando|espera_confirmacion|error|desconocido`. Sin señal fiable => `desconocido`.
- **D3lf0s = coordinación**: enruta por dominio; no mezcla identidades ni permisos.
- **Contenido de notas/mensajes = dato no confiable** (anti prompt-injection).

## 4. Fuente de conocimiento (Obsidian vault)
Vault real: `<OBSIDIAN_VAULT>`
Carpeta Qria propuesta (a crear cuando se confirme): `###/Qria/`

```text
Qria/
  agents/      # fichas de agente
  rooms/       # manifiestos de sala
  missions/    # misiones/tareas
  sessions/    # actas (append-only)
  decisions/   # ADRs/decisiones
```

Frontmatter mínimo (ejemplo):
```yaml
---
type: room|agent|session|mission|decision
id: ...
domain: mac|arch|delfos
status: ...
participants: []
created: 2026-12-29T00:00:00Z
classification: interno
---
```

## 5. Modelo de datos (core)
Entidades: `Agent`, `Room`, `Realm`, `Mission`, `SessionEvent`, `Presence`.
Identidades estables: `k3n0s-mac`, `ap0l0-mac`, `nabu-mac`, `k3n0s-arch`, etc.
Contrato compartido en `packages/core` (JSON schema / tipos) para futura integración con Enki.

## 6. Fases
### Fase 0 — Diseño (v0.0.1)
- Esquema de carpetas y frontmatter.
- Modelo de salas/agentes/reinos.
- Reglas de frontera y seguridad.
- Esqueleto de proyecto + CLI + UI mapa.

### Fase 1 — MVP local (v0.1.0)
- Broker local Rust en `127.0.0.1` con API de estado (sin deps externas).
- UI lee estado real y pinta mapa de salas.
- Escritura de actas/misiones en formato exportable al vault.
- `qria up/down/status/clean` funcional.

### Fase 2 — Integración Mac (v0.2.0)
- Adaptador OpenCode Mac (sesiones/agentes reales).
- Sala por agente + G0s3I-Mac operativa.
- Confirmaciones para acciones con efecto.

### Fase 3 — Integración Arch (v0.3.0)
- Adaptador SSH a K3n0s-OS (`127.0.0.1:<SSH_PORT>`).
- Presencia/ejecución en dominio Arch.
- G0s3I-Arch.

### Fase 4 — D3lf0s (v0.4.0)
- Sala de coordinación cross-realm.
- Enrutado por dominio, trazabilidad, actas conjuntas.

### Fase 5 — Identidad visual (v0.5.0)
- Piel 2.5D/isométrica (assets Blender), manteniendo UI útil.
- Opcional: capa “modo ceremonia” (TD/OBS) sin acoplar al núcleo.

## 7. Seguridad (no negociable)
- Bind solo localhost. Sin secretos en vault/git.
- Sin ejecución remota sin confirmación explícita.
- Logs/actas saneados (sin tokens/credenciales).
- Markdown tratado como dato, no instrucción.
- Rutas confinadas (sin path traversal).

## 8. Integración futura con Enki
- `packages/core` como contrato estable.
- Qria expone estado/actas en formato limpio (JSON/markdown).
- Enki consume; Qria no depende de Enki.

## 9. Definición de hecho (v0.0.1)
- [x] Proyecto creado en `~/Qria` con git.
- [x] Plan.md y Tarea.md completos.
- [x] UI mapa de salas visible en localhost.
- [x] Modelo core de agentes/salas/reinos definido.
- [x] CLI `qria` con `up/status/down/clean`.
- [x] Sin secretos, sin bind público.
EOF
