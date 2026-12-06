//! Formato de pesos colombianos: `$1.234.567,89` (punto de miles, coma decimal).

/// Da formato a un valor en pesos. Omite los decimales si son «,00».
pub fn pesos(x: f64) -> String {
    let neg = x < 0.0;
    let centavos = (x.abs() * 100.0 + 1e-6).round() as u64;
    let (ent, dec) = (centavos / 100, centavos % 100);
    let digitos = ent.to_string();
    let mut con_puntos = String::new();
    for (i, c) in digitos.chars().enumerate() {
        if i > 0 && (digitos.len() - i) % 3 == 0 {
            con_puntos.push('.');
        }
        con_puntos.push(c);
    }
    let cuerpo = if dec == 0 { con_puntos } else { format!("{con_puntos},{dec:02}") };
    if neg { format!("-${cuerpo}") } else { format!("${cuerpo}") }
}

/// Da formato a un porcentaje con coma decimal y sin ceros sobrantes: `3,56 %`.
pub fn porcentaje(p: f64) -> String {
    let mut s = format!("{p:.4}");
    while s.contains('.') && (s.ends_with('0') || s.ends_with('.')) {
        s.pop();
    }
    format!("{} %", s.replace('.', ","))
}

#[cfg(test)]
mod pruebas {
    use super::*;

    #[test]
    fn pesos_con_miles_y_decimales() {
        assert_eq!(pesos(1_234_567.0), "$1.234.567");
        assert_eq!(pesos(84_311.5), "$84.311,50");
        assert_eq!(pesos(0.0), "$0");
        assert_eq!(pesos(952.0), "$952");
        assert_eq!(pesos(-1_000.25), "-$1.000,25");
    }

    #[test]
    fn porcentajes_sin_ceros_sobrantes() {
        assert_eq!(porcentaje(3.56), "3,56 %");
        assert_eq!(porcentaje(7.735), "7,735 %");
        assert_eq!(porcentaje(10.0), "10 %");
    }
}
