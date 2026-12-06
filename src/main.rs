use calc_pasarelas::config::{self, Config};
use calc_pasarelas::formato::{pesos, porcentaje};
use calc_pasarelas::{cobrar, ganancia, precio_equilibrio, precio_para_recibir};
use std::process::ExitCode;

const EJEMPLO: &str = include_str!("../tarifas.ejemplo.toml");

const AYUDA: &str = "calc-pasarelas: costos de pasarelas de pago para tiendas en Colombia

USO
  calc-pasarelas planes
  calc-pasarelas cobrar    <monto>  --plan <nombre> [--cuotas N]
  calc-pasarelas recibir   <neto>   --plan <nombre> [--cuotas N]
  calc-pasarelas equilibrio <costo> --plan <nombre> [--unidades N] [--flete PESOS] [--gravado]
  calc-pasarelas ganancia  <precio> --costo <costo> --plan <nombre> [--flete PESOS] [--gravado]

OPCIONES
  --config <archivo>   archivo de tarifas (si falta: $CALC_PASARELAS_CONFIG, ./tarifas.toml o los valores de EJEMPLO)
  --plan <nombre>      plan definido en el archivo de tarifas (ver `planes`)

Los montos son pesos colombianos; escriba 1959000 o 1959000.50. Los porcentajes y el fijo del archivo van sin IVA.";

fn cargar(ruta: Option<String>) -> Result<(Config, bool), String> {
    let ruta = ruta.or_else(|| std::env::var("CALC_PASARELAS_CONFIG").ok()).or_else(|| {
        std::path::Path::new("tarifas.toml").exists().then(|| "tarifas.toml".to_string())
    });
    match ruta {
        Some(r) => {
            let t = std::fs::read_to_string(&r).map_err(|e| format!("no pude leer {r}: {e}"))?;
            Ok((config::parsear(&t).map_err(|e| format!("{r}: {e}"))?, false))
        }
        None => Ok((config::parsear(EJEMPLO)?, true)),
    }
}

struct Args {
    pos: Vec<String>,
    opts: Vec<(String, Option<String>)>,
}

impl Args {
    fn parsear(v: &[String]) -> Args {
        let (mut pos, mut opts) = (vec![], vec![]);
        let mut i = 0;
        while i < v.len() {
            if let Some(k) = v[i].strip_prefix("--") {
                if matches!(k, "gravado") {
                    opts.push((k.to_string(), None));
                } else {
                    opts.push((k.to_string(), v.get(i + 1).cloned()));
                    i += 1;
                }
            } else {
                pos.push(v[i].clone());
            }
            i += 1;
        }
        Args { pos, opts }
    }
    fn valor(&self, k: &str) -> Option<String> {
        self.opts.iter().find(|(c, _)| c == k).and_then(|(_, v)| v.clone())
    }
    fn tiene(&self, k: &str) -> bool {
        self.opts.iter().any(|(c, _)| c == k)
    }
    fn num(&self, k: &str, defecto: f64) -> Result<f64, String> {
        match self.valor(k) {
            None => Ok(defecto),
            Some(v) => v.replace(',', ".").parse().map_err(|_| format!("--{k}: «{v}» no es un número")),
        }
    }
    fn primero(&self, que: &str) -> Result<f64, String> {
        let v = self.pos.get(1).ok_or_else(|| format!("falta {que}"))?;
        v.replace(',', ".").parse().map_err(|_| format!("«{v}» no es un número"))
    }
}

fn ejecutar(v: Vec<String>) -> Result<(), String> {
    let a = Args::parsear(&v);
    let orden = a.pos.first().map(String::as_str).unwrap_or("ayuda");
    if matches!(orden, "ayuda" | "-h" | "help") || a.tiene("help") {
        println!("{AYUDA}");
        return Ok(());
    }
    let (cfg, es_ejemplo) = cargar(a.valor("config"))?;
    if es_ejemplo {
        eprintln!("AVISO: usando tarifas de EJEMPLO. Cree tarifas.toml con las de su cuenta (ver tarifas.ejemplo.toml).");
    }
    let iva = cfg.iva;
    if orden == "planes" {
        for p in &cfg.planes {
            println!(
                "{}: {} + {} (sin IVA){}",
                p.nombre,
                porcentaje(p.pct),
                pesos(p.fijo),
                if p.retencion_pct > 0.0 { format!(", retenciones {}", porcentaje(p.retencion_pct)) } else { String::new() }
            );
        }
        return Ok(());
    }
    let plan = cfg.plan(&a.valor("plan").ok_or("falta --plan <nombre> (vea `planes`)")?)?;
    let cuotas = a.num("cuotas", 0.0)? as u32;
    match orden {
        "cobrar" => {
            let monto = a.primero("el monto")?;
            let c = cobrar(monto, plan, iva, cuotas)?;
            println!("Total cobrado:            {}", pesos(c.monto));
            println!(
                "Comisión por cobro:     − {}   ({} + {}, con IVA)",
                pesos(c.comision),
                porcentaje(plan.tasa_comision(iva) * 100.0),
                pesos(plan.fijo_con_iva(iva))
            );
            if cuotas > 0 {
                println!("Cargo por {cuotas} cuotas:      − {}", pesos(c.cuotas));
            }
            if plan.retencion_pct > 0.0 {
                println!("Retenciones:            − {}   ({})", pesos(c.retenciones), porcentaje(plan.retencion_pct));
            }
            println!("Llega a su cuenta:        {}", pesos(c.neto));
        }
        "recibir" => {
            let neto = a.primero("el neto")?;
            let p = precio_para_recibir(neto, plan, iva, cuotas)?;
            println!("Para que lleguen {} hay que cobrar {}", pesos(neto), pesos(p));
        }
        "equilibrio" => {
            let costo = a.primero("el costo")?;
            let n = a.num("unidades", 1.0)? as u32;
            let flete = a.num("flete", 0.0)?;
            let p = precio_equilibrio(costo, n, flete, a.tiene("gravado"), plan, iva);
            println!("Precio por unidad con ganancia 0: {}", pesos(p));
        }
        "ganancia" => {
            let precio = a.primero("el precio")?;
            let costo = a.num("costo", f64::NAN)?;
            if costo.is_nan() {
                return Err("falta --costo".into());
            }
            let flete = a.num("flete", 0.0)?;
            let com = cobrar(precio, plan, iva, 0)?.comision;
            println!("Ganancia: {}", pesos(ganancia(precio, costo, com, flete, a.tiene("gravado"), iva)));
        }
        otro => return Err(format!("orden desconocida «{otro}». Use `ayuda`.")),
    }
    Ok(())
}

fn main() -> ExitCode {
    match ejecutar(std::env::args().skip(1).collect()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(e) => {
            eprintln!("error: {e}");
            ExitCode::from(2)
        }
    }
}
