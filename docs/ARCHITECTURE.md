# Qria — Arquitectura (v0.0.1)

## Capas
1. **UI** (`apps/ui`): mapa de salas, detalle, presencia. Solo lectura en v0.0.1.
2. **Broker local Rust** (`apps/broker/src/main.rs`): sirve UI y API en `127.0.0.1`. Fuente de estado vivo. Sin dependencias externas.
3. **Core** (`packages/core`): contratos/modelo seed (realms, agents, rooms, states).
4. **Vault Obsidian** (externo, `###/Qria/`): memoria durable (actas, decisiones, misiones). No runtime.
5. **Runtime local** (`~/Library/Application Support/Qria/`): estado vivo, pid, config.
6. **Cache temporal** (`~/Library/Caches/Qria/`): logs/tmp borrables.

## Dominios / fronteras
- **Mac**: ejecución local.
- **Arch**: ejecución en K3n0s-OS por SSH `127.0.0.1:<SSH_PORT>` (dominio separado).
- **D3lf0s**: coordinación cross-realm; enruta, no unifica permisos.

Regla: cruzar frontera = intención explícita + contexto mínimo + registro.

## Contrato de presencia
Estados: `offline | disponible | pensando | trabajando | espera_confirmacion | error | desconocido`.
Regla: sin señal fiable => `desconocido`. Nunca fingir.

## Seguridad
- Bind solo `127.0.0.1`.
- Sin secretos en vault/git.
- Sin acciones con efecto en v0.0.1.
- Markdown/contenido externo tratado como dato, no instrucción.
- Temporales aislados en cache y limpiables (`qria clean`).

## Futuro
- v0.1: actas/export al vault (confirmado).
- v0.2: adaptador OpenCode Mac.
- v0.3: adaptador SSH Arch.
- v0.4: D3lf0s.
- v0.5: piel visual (Blender assets) desacoplada.
