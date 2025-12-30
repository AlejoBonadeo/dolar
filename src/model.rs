use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Cotizacion {
    pub moneda: String,
    pub casa: String,
    pub nombre: String,
    pub compra: f32,
    pub venta: f32,

    // Mapeo desde JSON "fechaActualizacion" -> fecha_actualizacion (snake_case en Rust)
    #[serde(rename = "fechaActualizacion")]
    pub fecha_actualizacion: String,
}

// Struct que almacenaremos con confy
#[derive(Debug, Serialize, Deserialize)]
pub struct StoreConfig {
    pub last_saved: Option<DateTime<Utc>>,
    pub cotizaciones: Vec<Cotizacion>,
}

impl Default for StoreConfig {
    fn default() -> Self {
        Self {
            last_saved: None,
            cotizaciones: Vec::new(),
        }
    }
}
