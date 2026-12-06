# calc-pasarelas-co

Calculadora de costos de pasarelas de pago para tiendas en Colombia, escrita en Rust, **sin dependencias**.
Responde cuatro preguntas que toda tienda se hace al cobrar en línea:

1. **¿Cuánto me descuentan?** Comisión (porcentaje + fijo, con IVA), cargo por cuotas sin interés y retenciones.
2. **¿Cuánto llega a mi cuenta?**
3. **¿Cuánto debo cobrar para que me lleguen X pesos?**
4. **¿Cuál es el precio con el que no pierdo ni gano?** (costo, flete, producto gravado o exento)

Sirve igual para una pasarela con porcentaje + fijo, o para un crédito al cliente con porcentaje sobre el total que paga
(sin fijo). Las tarifas no van en el código: se escriben en un archivo `tarifas.toml`.

> No está afiliada ni respaldada por ninguna pasarela de pago. Las tarifas de `tarifas.ejemplo.toml` son **ilustrativas**:
> use las de su cuenta y contraste siempre con el simulador de su plataforma. Esto no es asesoría tributaria ni contable.

## Instalar y probar

```bash
cargo build --release          # Rust 1.75 o superior; no descarga dependencias
cargo test                     # 13 pruebas
cp tarifas.ejemplo.toml tarifas.toml   # y edítelo con sus tarifas
./target/release/calc-pasarelas planes
```

## Uso

```text
$ calc-pasarelas cobrar 1000000 --plan pasarela_7dias
Total cobrado:            $1.000.000
Comisión por cobro:     − $36.552   (3,56 % + $952, con IVA)
Retenciones:            − $19.140   (1,914 %)
Llega a su cuenta:        $944.308

$ calc-pasarelas cobrar 1090000 --plan credito_30dias        # % sobre el TOTAL que paga el cliente
Comisión por cobro:     − $84.311,50   (7,735 % + $0, con IVA)
Llega a su cuenta:        $1.005.688,50

$ calc-pasarelas recibir 944308 --plan pasarela_7dias
Para que lleguen $944.308 hay que cobrar $1.000.000

$ calc-pasarelas equilibrio 1000000 --plan pasarela_sin_retencion --flete 30000 [--gravado] [--unidades N]
$ calc-pasarelas ganancia 1200000 --costo 1000000 --plan pasarela_7dias --flete 30000 [--gravado]
```

## Cómo se calcula

* Los porcentajes y el fijo del archivo van **sin IVA**, como los muestran las pantallas de las plataformas.
* `comisión = monto × pct × (1 + IVA) + fijo × (1 + IVA)`. El IVA por defecto es 19 % (`iva = 0.19`).
* Con `redondear = true` el porcentaje con IVA se redondea a dos decimales antes de aplicarlo (2,99 % × 1,19 = 3,5581 % → 3,56 %).
  **Es una regla observada contrastando con un simulador, no una norma publicada**; si su plataforma no redondea, déjelo en `false`.
* `retencion` (% del monto) se descuenta aparte de la comisión. Tratarla como costo o como anticipo de impuestos lo decide su contador.
* `cuotas_N = x` es el cargo extra en % sin IVA por ofrecer N cuotas sin interés; se suma a la comisión.
* Producto gravado: el margen se calcula sin IVA, `(precio − costo) / 1,19`. Ganancia = margen − comisión − flete.

## Como skill de Claude Code

La carpeta [`skill/calc-pasarelas-co`](skill/calc-pasarelas-co/SKILL.md) trae una skill que le enseña a Claude Code a usar este
programa y a mostrar fórmula y pasos. Cópiela a `~/.claude/skills/` (o `.claude/skills/` de su proyecto).

## Estado y límites

Versión 0.1. Solo pesos colombianos, un monto por cálculo, sin conexión a ninguna plataforma (no envía ni lee datos de nadie).
Contribuciones, tarifas de otras pasarelas y casos de contraste con simuladores son bienvenidos (issues y pull requests).

## Licencia

MIT. Ver [LICENSE](LICENSE).
