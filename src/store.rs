use crate::model::{Cotizacion, StoreConfig};
use chrono::{DateTime, Utc};
use confy;

/// Nombre de la app que usaremos con confy
const APP_NAME: &str = "dolar";

pub fn load() -> Option<StoreConfig> {
    // confy::load returns default if config missing
    match confy::load(APP_NAME, None) {
        Ok(cfg) => {
            if cfg.cotizaciones.is_empty() {
                None
            } else {
                Some(cfg)
            }
        }
        Err(_) => None,
    }
}

pub fn save(cotizaciones: Vec<Cotizacion>) -> Result<(), Box<dyn std::error::Error>> {
    let mut cfg = confy::load::<StoreConfig>(APP_NAME, None)?;
    cfg.cotizaciones = cotizaciones;
    cfg.last_saved = Some(Utc::now());
    confy::store(APP_NAME, None, &cfg)?;
    Ok(())
}

/// Chequea si la data guardada es "reciente".
/// Definimos "reciente" como last_saved dentro de los últimos `minutes` minutos.
pub fn is_recent(cfg: &StoreConfig, minutes: i64) -> bool {
    if let Some(last) = cfg.last_saved {
        let elapsed = Utc::now() - last;
        elapsed.num_minutes() <= minutes
    } else {
        false
    }
}
