# Cómo contribuir

Gracias por querer mejorar `calc-pasarelas-co`. Lo que más ayuda:

* **Tarifas de otras pasarelas** (plantillas en `tarifas.ejemplo.toml`), siempre marcadas como ejemplo y con su fecha de verificación.
* **Casos de contraste:** un monto, el plan y lo que muestra el simulador de la plataforma. Si el programa no coincide al peso, abra un issue con esos datos.
* **Pruebas, documentación y correcciones.**

Reglas simples:

1. `cargo test` debe pasar y el proyecto sigue **sin dependencias** externas.
2. No incluya tarifas privadas, datos de clientes ni claves en ningún archivo.
3. Los valores de ejemplo son ilustrativos; el README no ofrece asesoría tributaria ni contable.
