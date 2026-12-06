//! Calculadora de costos de pasarelas de pago para tiendas en Colombia.
//!
//! Modelo: cada pasarela se describe como un [`Plan`] con el porcentaje y el fijo **sin IVA** tal
//! como los muestran las pantallas de las plataformas. La comisión real suma el IVA:
//! `comisión = monto × pct × (1 + IVA) + fijo × (1 + IVA)`.
//!
//! Algunas plataformas redondean el porcentaje con IVA a dos decimales (p. ej. 2,99 % × 1,19 =
//! 3,5581 % se cobra como 3,56 %); eso se activa con `redondear = true` en el plan. Es una regla
//! observada al contrastar con simuladores, no una norma publicada: verifique con su cuenta.

pub mod config;
pub mod formato;

/// IVA general en Colombia.
pub const IVA_DEFECTO: f64 = 0.19;

/// Tarifa de una pasarela (valores SIN IVA, como los muestra la pantalla de la plataforma).
#[derive(Debug, Clone, PartialEq)]
pub struct Plan {
    pub nombre: String,
    /// Porcentaje de comisión, en %, sin IVA (2,99 significa 2,99 %).
    pub pct: f64,
    /// Valor fijo por cobro, en pesos, sin IVA.
    pub fijo: f64,
    /// Retenciones que se descuentan aparte, en % del monto cobrado (0 si no aplican).
    pub retencion_pct: f64,
    /// Redondear a dos decimales el porcentaje con IVA (comportamiento observado en algunos simuladores).
    pub redondear_pct: bool,
    /// Cargo extra por cuotas sin interés: (número de cuotas, % sin IVA).
    pub cuotas: Vec<(u32, f64)>,
}

impl Plan {
    pub fn nuevo(nombre: &str, pct: f64, fijo: f64) -> Self {
        Plan { nombre: nombre.to_string(), pct, fijo, retencion_pct: 0.0, redondear_pct: false, cuotas: vec![] }
    }

    fn con_iva(&self, p: f64, iva: f64) -> f64 {
        let x = p * (1.0 + iva);
        if self.redondear_pct {
            (x * 100.0 + 1e-6).round() / 100.0
        } else {
            x
        }
    }

    /// Tasa de comisión con IVA, como fracción (0,0356 para 3,56 %).
    pub fn tasa_comision(&self, iva: f64) -> f64 {
        self.con_iva(self.pct, iva) / 100.0
    }

    /// Valor fijo con IVA.
    pub fn fijo_con_iva(&self, iva: f64) -> f64 {
        self.fijo * (1.0 + iva)
    }

    /// Tasa del cargo por cuotas con IVA, como fracción. 0 cuotas = sin cargo.
    pub fn tasa_cuotas(&self, n: u32, iva: f64) -> Result<f64, String> {
        if n == 0 {
            return Ok(0.0);
        }
        match self.cuotas.iter().find(|(c, _)| *c == n) {
            Some((_, p)) => Ok(self.con_iva(*p, iva) / 100.0),
            None => Err(format!("el plan «{}» no tiene cargo configurado para {} cuotas", self.nombre, n)),
        }
    }
}

/// Redondea a centavos (con una pequeña tolerancia para errores de coma flotante).
pub fn r2(x: f64) -> f64 {
    let e = if x >= 0.0 { 1e-6 } else { -1e-6 };
    ((x * 100.0) + e).round() / 100.0
}

/// Resultado de un cobro.
#[derive(Debug, Clone, PartialEq)]
pub struct Cobro {
    pub monto: f64,
    pub comision: f64,
    pub cuotas: f64,
    pub retenciones: f64,
    pub neto: f64,
}

/// Qué pasa si se cobra `monto`: comisión, cargo por cuotas, retenciones y neto que llega.
pub fn cobrar(monto: f64, plan: &Plan, iva: f64, cuotas: u32) -> Result<Cobro, String> {
    if monto < 0.0 {
        return Err("el monto no puede ser negativo".into());
    }
    let comision = monto * plan.tasa_comision(iva) + plan.fijo_con_iva(iva);
    let extra = monto * plan.tasa_cuotas(cuotas, iva)?;
    let ret = monto * plan.retencion_pct / 100.0;
    Ok(Cobro { monto: r2(monto), comision: r2(comision), cuotas: r2(extra), retenciones: r2(ret), neto: r2(monto - comision - extra - ret) })
}

/// Cuánto cobrar para que lleguen `neto` pesos.
pub fn precio_para_recibir(neto: f64, plan: &Plan, iva: f64, cuotas: u32) -> Result<f64, String> {
    let tasa = plan.tasa_comision(iva) + plan.tasa_cuotas(cuotas, iva)? + plan.retencion_pct / 100.0;
    if tasa >= 1.0 {
        return Err("las tasas suman 100 % o más: no hay precio que deje ese neto".into());
    }
    Ok(r2((neto + plan.fijo_con_iva(iva)) / (1.0 - tasa)))
}

/// Ganancia = margen − comisión − flete. El margen de un producto gravado se calcula sin IVA.
pub fn ganancia(precio: f64, costo: f64, comision: f64, flete: f64, gravado: bool, iva: f64) -> f64 {
    let margen = if gravado { (precio - costo) / (1.0 + iva) } else { precio - costo };
    r2(margen - comision - flete)
}

/// Precio por unidad con ganancia 0 (comisión del plan sobre el total de `unidades`; el flete
/// total lo asume la tienda). No incluye retenciones ni cuotas.
pub fn precio_equilibrio(costo: f64, unidades: u32, flete_total: f64, gravado: bool, plan: &Plan, iva: f64) -> f64 {
    let n = unidades.max(1) as f64;
    let (pct, fijo) = (plan.tasa_comision(iva), plan.fijo_con_iva(iva));
    if gravado {
        r2((n * costo / (1.0 + iva) + fijo + flete_total) / (n * (1.0 / (1.0 + iva) - pct)))
    } else {
        r2((n * costo + fijo + flete_total) / (n * (1.0 - pct)))
    }
}

#[cfg(test)]
mod pruebas {
    use super::*;

    fn mp7() -> Plan {
        let mut p = Plan::nuevo("mp7", 2.99, 800.0);
        p.retencion_pct = 1.914;
        p.redondear_pct = true;
        p.cuotas = vec![(6, 8.5), (12, 15.5)];
        p
    }

    #[test]
    fn porcentaje_con_iva_se_redondea_a_dos_decimales() {
        assert!((mp7().tasa_comision(IVA_DEFECTO) - 0.0356).abs() < 1e-12);
        assert!((Plan { redondear_pct: true, ..Plan::nuevo("i", 3.29, 800.0) }.tasa_comision(IVA_DEFECTO) - 0.0392).abs() < 1e-12);
        assert!((Plan { redondear_pct: true, ..Plan::nuevo("c", 2.79, 800.0) }.tasa_comision(IVA_DEFECTO) - 0.0332).abs() < 1e-12);
    }

    #[test]
    fn cobro_de_un_millon_con_tarjeta() {
        // 1.000.000 × 3,56 % + 952 = 36.552 ; retenciones 1,914 % = 19.140
        let c = cobrar(1_000_000.0, &mp7(), IVA_DEFECTO, 0).unwrap();
        assert_eq!(c.comision, 36_552.0);
        assert_eq!(c.retenciones, 19_140.0);
        assert_eq!(c.cuotas, 0.0);
        assert_eq!(c.neto, 944_308.0);
    }

    #[test]
    fn cuotas_con_iva_redondeado() {
        // 8,50 % × 1,19 = 10,115 → 10,12 % ; 15,50 % × 1,19 = 18,445 → 18,45 %
        assert_eq!(cobrar(1_000_000.0, &mp7(), IVA_DEFECTO, 6).unwrap().cuotas, 101_200.0);
        assert_eq!(cobrar(1_000_000.0, &mp7(), IVA_DEFECTO, 12).unwrap().cuotas, 184_500.0);
    }

    #[test]
    fn cuotas_no_configuradas_dan_error() {
        assert!(cobrar(1000.0, &mp7(), IVA_DEFECTO, 9).is_err());
    }

    #[test]
    fn comision_sobre_el_total_sin_fijo_ni_redondeo() {
        // 6,5 % + IVA = 7,735 % del total que paga el cliente
        let addi = Plan::nuevo("addi", 6.5, 0.0);
        let c = cobrar(1_090_000.0, &addi, IVA_DEFECTO, 0).unwrap();
        assert_eq!(c.comision, 84_311.5);
        assert_eq!(c.neto, 1_005_688.5);
    }

    #[test]
    fn precio_para_recibir_es_inverso_de_cobrar() {
        let p = precio_para_recibir(944_308.0, &mp7(), IVA_DEFECTO, 0).unwrap();
        assert!((p - 1_000_000.0).abs() <= 0.01, "{p}");
        let c = cobrar(p, &mp7(), IVA_DEFECTO, 0).unwrap();
        assert!((c.neto - 944_308.0).abs() <= 0.02);
    }

    #[test]
    fn precio_de_equilibrio_da_ganancia_cero() {
        let plan = Plan { retencion_pct: 0.0, ..mp7() };
        for gravado in [false, true] {
            let p = precio_equilibrio(1_000_000.0, 3, 90_000.0, gravado, &plan, IVA_DEFECTO);
            let com = cobrar(3.0 * p, &plan, IVA_DEFECTO, 0).unwrap().comision;
            assert!(ganancia(3.0 * p, 3_000_000.0, com, 90_000.0, gravado, IVA_DEFECTO).abs() < 1.0);
        }
    }

    #[test]
    fn tasas_de_100_por_ciento_no_tienen_solucion() {
        let mut p = Plan::nuevo("x", 90.0, 0.0);
        p.retencion_pct = 20.0;
        assert!(precio_para_recibir(1000.0, &p, IVA_DEFECTO, 0).is_err());
    }

    #[test]
    fn monto_negativo_falla() {
        assert!(cobrar(-1.0, &mp7(), IVA_DEFECTO, 0).is_err());
    }
}
