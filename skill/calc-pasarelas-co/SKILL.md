---
name: calc-pasarelas-co
description: Calcula costos de pasarelas de pago en Colombia (comisión con IVA, retenciones, cuotas sin interés, neto que llega, precio para recibir X, precio de equilibrio) con el programa calc-pasarelas. Úsala cuando pregunten cuánto cobra una pasarela, cuánto llega a la cuenta, cuánto cobrar para recibir un valor o cuál es el precio sin pérdida.
---

# calc-pasarelas-co

1. Asegúrese de que existe el binario `calc-pasarelas` (`cargo build --release` en la carpeta del proyecto) y un `tarifas.toml`
   con las tarifas **de la cuenta del usuario** (sin IVA, como las muestra la pantalla de la plataforma). Si solo existen las
   de ejemplo, dígalo: el resultado es ilustrativo.
2. Elija la orden: `cobrar <monto>`, `recibir <neto>`, `equilibrio <costo>`, `ganancia <precio> --costo <costo>`; siempre con `--plan <nombre>` (vea `planes`).
3. Responda con **las cifras del programa, la fórmula y los pasos** (comisión = monto × % con IVA + fijo con IVA; llega = monto − comisión − cuotas − retenciones). No invente tarifas ni las dé por vigentes: pídalas al usuario o cítelas de su archivo.
4. Si el usuario compara con un simulador y no coincide, revise primero `redondear` y si las tarifas del archivo son sin IVA.
5. No es asesoría tributaria: retenciones e IVA descontable los decide el contador.
