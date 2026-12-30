<p align="center">
  <img src="apps/ui/assets/logo-wordmark.svg" alt="Qria — Hollow Product" width="720" />
</p>

# Qria (Curia)

Oficina/taller virtual local de Maxasum D.Hollow para interactuar con agentes por salas.

- **Mac realm**: K3N0S, Ap0l0, NabU + G0s3I-Mac
- **Arch realm**: agentes en K3n0s-OS (dominio separado) + G0s3I-Arch
- **D3lf0s**: sala de coordinación conjunta (Mac + Arch)

Qria expone una UI web local con mapa de salas y un broker local en Rust. El estado real se muestra tal cual; si no hay señal, aparece como `desconocido`.

## Comandos (CLI)

```bash
qria on       # Enciende Qria (broker local + Tailscale Serve)
qria off      # Apaga Qria (local + tailnet)
qria status   # Muestra estado, health y salas/presencia real
qria open     # Abre la UI en el navegador
qria logs     # Muestra logs en vivo
qria restart  # Reinicia Qria
qria clean    # Borra SOLO temporales (caché/logs)
qria clean --state  # Borra estado runtime (pide confirmación)
qria help     # Ayuda
```

Alias: `up/start` = `on`, `down/stop` = `off`.


