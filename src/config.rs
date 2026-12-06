//! Lector mínimo de archivos de tarifas (subconjunto de TOML, sin dependencias).
//!
//! ```text
//! iva = 0.19                 # opcional
//!
//! [mi_plan]
//! pct = 2.99                 # % sin IVA, como lo muestra la pantalla
//! fijo = 800                 # pesos sin IVA
//! retencion = 1.914          # % del monto, opcional
//! redondear = true           # redondear a 2 decimales el % con IVA, opcional
//! cuotas_6 = 8.5             # cargo % sin IVA por 6 cuotas sin interés, opcional
//! ```

use crate::{Plan, IVA_DEFECTO};

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub iva: f64,
    pub planes: Vec<Plan>,
}

impl Config {
    pub fn plan(&self, nombre: &str) -> Result<&Plan, String> {
        self.planes.iter().find(|p| p.nombre == nombre).ok_or_else(|| {
            let nombres: Vec<&str> = self.planes.iter().map(|p| p.nombre.as_str()).collect();
            format!("no existe el plan «{nombre}». Planes disponibles: {}", nombres.join(", "))
        })
    }
}

fn numero(v: &str, linea: usize) -> Result<f64, String> {
    v.replace(',', ".").parse::<f64>().map_err(|_| format!("línea {linea}: «{v}» no es un número"))
}

/// Interpreta el texto de un archivo de tarifas.
pub fn parsear(texto: &str) -> Result<Config, String> {
    let mut iva = IVA_DEFECTO;
    let mut planes: Vec<Plan> = Vec::new();
    for (i, cruda) in texto.lines().enumerate() {
        let n = i + 1;
        let linea = cruda.split('#').next().unwrap_or("").trim();
        if linea.is_empty() {
            continue;
        }
        if let Some(nombre) = linea.strip_prefix('[').and_then(|l| l.strip_suffix(']')) {
            let nombre = nombre.trim();
            if nombre.is_empty() {
                return Err(format!("línea {n}: sección sin nombre"));
            }
            if planes.iter().any(|p| p.nombre == nombre) {
                return Err(format!("línea {n}: el plan «{nombre}» está repetido"));
            }
            planes.push(Plan::nuevo(nombre, 0.0, 0.0));
            continue;
        }
        let (clave, valor) = linea.split_once('=').ok_or_else(|| format!("línea {n}: se esperaba «clave = valor»"))?;
        let (clave, valor) = (clave.trim(), valor.trim().trim_matches('"'));
        match planes.last_mut() {
            None => match clave {
                "iva" => iva = numero(valor, n)?,
                _ => return Err(format!("línea {n}: «{clave}» debe ir dentro de un plan [nombre]")),
            },
            Some(p) => match clave {
                "pct" => p.pct = numero(valor, n)?,
                "fijo" => p.fijo = numero(valor, n)?,
                "retencion" => p.retencion_pct = numero(valor, n)?,
                "redondear" => {
                    p.redondear_pct = match valor {
                        "true" | "si" | "sí" => true,
                        "false" | "no" => false,
                        _ => return Err(format!("línea {n}: «redondear» debe ser true o false")),
                    }
                }
                "descripcion" => {}
                c if c.starts_with("cuotas_") => {
                    let cuotas: u32 = c["cuotas_".len()..].parse().map_err(|_| format!("línea {n}: «{c}» no es de la forma cuotas_<número>"))?;
                    p.cuotas.push((cuotas, numero(valor, n)?));
                }
                _ => return Err(format!("línea {n}: clave desconocida «{clave}»")),
            },
        }
    }
    if planes.is_empty() {
        return Err("el archivo no define ningún plan".into());
    }
    Ok(Config { iva, planes })
}

#[cfg(test)]
mod pruebas {
    use super::*;

    const EJ: &str = "iva = 0.19\n# comentario\n[a]\npct = 2,99\nfijo = 800\nretencion = 1.914\nredondear = true\ncuotas_6 = 8.5\n[b]\npct = 6.5\nfijo = 0\n";

    #[test]
    fn lee_planes_y_valores() {
        let c = parsear(EJ).unwrap();
        assert_eq!(c.iva, 0.19);
        assert_eq!(c.planes.len(), 2);
        let a = c.plan("a").unwrap();
        assert_eq!((a.pct, a.fijo, a.retencion_pct, a.redondear_pct), (2.99, 800.0, 1.914, true));
        assert_eq!(a.cuotas, vec![(6, 8.5)]);
        assert_eq!(c.plan("b").unwrap().pct, 6.5);
    }

    #[test]
    fn errores_claros() {
        assert!(parsear("").is_err());
        assert!(parsear("[a]\npct = x\n").unwrap_err().contains("línea 2"));
        assert!(parsear("[a]\nzzz = 1\n").unwrap_err().contains("clave desconocida"));
        assert!(parsear("pct = 1\n").unwrap_err().contains("dentro de un plan"));
        assert!(parsear("[a]\n[a]\n").unwrap_err().contains("repetido"));
        assert!(parsear(EJ).unwrap().plan("z").unwrap_err().contains("Planes disponibles: a, b"));
    }
}
