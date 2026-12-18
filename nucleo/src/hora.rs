//! Hora y fecha locales sin dependencias pesadas: `localtime_r` de libc
//! (bionic en Android) y nombres en español.

#[derive(Clone, Copy, Debug, Default)]
pub struct HoraLocal {
    pub hora: u32,
    pub minuto: u32,
    pub dia: u32,
    pub mes: u32,
    pub anio: i32,
    /// 0 = domingo … 6 = sábado, como `tm_wday`.
    pub dia_semana: u32,
}

/// Hora local del reloj del sistema.
pub fn ahora() -> HoraLocal {
    let segundos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs() as i64)
        .unwrap_or(0);
    let t = segundos as libc::time_t;
    let mut tm: libc::tm = unsafe { std::mem::zeroed() };
    // SAFETY: `t` es un time_t válido y `tm` apunta a memoria propia;
    // localtime_r escribe ahí y devuelve el mismo puntero (o nulo si falla).
    let ok = unsafe { !libc::localtime_r(&t, &mut tm).is_null() };
    if !ok {
        return HoraLocal::default();
    }
    HoraLocal {
        hora: tm.tm_hour as u32,
        minuto: tm.tm_min as u32,
        dia: tm.tm_mday as u32,
        mes: (tm.tm_mon + 1) as u32,
        anio: tm.tm_year + 1900,
        dia_semana: tm.tm_wday as u32,
    }
}

pub fn nombre_mes(mes: u32) -> &'static str {
    const MESES: [&str; 12] = [
        "enero",
        "febrero",
        "marzo",
        "abril",
        "mayo",
        "junio",
        "julio",
        "agosto",
        "septiembre",
        "octubre",
        "noviembre",
        "diciembre",
    ];
    if !(1..=12).contains(&mes) {
        return "";
    }
    MESES[mes as usize - 1]
}

pub fn nombre_dia(dia: u32) -> &'static str {
    const DIAS: [&str; 7] = [
        "domingo",
        "lunes",
        "martes",
        "miércoles",
        "jueves",
        "viernes",
        "sábado",
    ];
    DIAS.get(dia as usize % 7).copied().unwrap_or("")
}

/// «18:42»
pub fn reloj(h: &HoraLocal) -> String {
    format!("{:02}:{:02}", h.hora, h.minuto)
}

/// «jueves 17 de diciembre»
pub fn fecha(h: &HoraLocal) -> String {
    format!(
        "{} {} de {}",
        nombre_dia(h.dia_semana),
        h.dia,
        nombre_mes(h.mes)
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nombres_y_formatos() {
        assert_eq!(nombre_mes(12), "diciembre");
        assert_eq!(nombre_mes(1), "enero");
        assert_eq!(nombre_mes(0), "");
        assert_eq!(nombre_dia(4), "jueves");
        assert_eq!(nombre_dia(7), "domingo");
        let h = HoraLocal {
            hora: 8,
            minuto: 5,
            dia: 17,
            mes: 12,
            anio: 2026,
            dia_semana: 4,
        };
        assert_eq!(reloj(&h), "08:05");
        assert_eq!(fecha(&h), "jueves 17 de diciembre");
    }

    #[test]
    fn ahora_devuelve_algo_plausible() {
        let h = ahora();
        assert!(h.hora < 24);
        assert!(h.minuto < 60);
        assert!((1..=12).contains(&h.mes));
        assert!(h.anio >= 2024);
    }
}
