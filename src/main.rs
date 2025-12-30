mod api;
mod model;
mod store;
mod ui;

use chrono::prelude::*;
use chrono::{Duration, Local};
use chrono_tz::Tz;
use std::env;
use tokio::time;

#[tokio::main]
async fn main() {
    // args
    let mut args = env::args().skip(1);
    match args.next().as_deref() {
        Some("save") => {
            println!("Modo: save —: iniciar scheduler (presiona Ctrl+C para detener) ...");
            if let Err(e) = scheduler_loop().await {
                eprintln!("Error en scheduler: {}", e);
            }
        }
        _ => {
            // Modo normal: primero intentar cargar store; si es reciente -> usar; si no -> fetch API
            // Criterio de "reciente": <= 20 minutos
            const FRESH_MINUTES: i64 = 20;
            if let Some(cfg) = store::load() {
                if store::is_recent(&cfg, FRESH_MINUTES) {
                    println!("Usando datos guardados (store).");
                    ui::render(&cfg.cotizaciones);
                    return;
                } else {
                    println!("Datos guardados no recientes (> {} min). Consultando API...", FRESH_MINUTES);
                }
            } else {
                println!("No hay datos guardados. Consultando API...");
            }

            match api::fetch_cotizaciones(None).await {
                Ok(cotizaciones) => {
                    // Mostrar y guardar en store (para la próxima ejecución)
                    ui::render(&cotizaciones);
                    if let Err(e) = store::save(cotizaciones) {
                        eprintln!("Advertencia: no se pudo guardar en store: {}", e);
                    }
                }
                Err(e) => eprintln!("Error consultando API: {}", e),
            }
        }
    }
}

/// Loop que calcula el próximo schedule en America/Argentina/Buenos_Aires (GMT-3),
/// y duerme hasta ese momento. Ejecuta tarea: fetch + save.
/// Horario: cada 15 minutos exactos (0,15,30,45), entre 10:00 y 16:59 (inclusive), excluyendo sábados y domingos.
async fn scheduler_loop() -> Result<(), Box<dyn std::error::Error>> {
    // Timezone Argentina (GMT-3, América/Argentina/Buenos_Aires)
    let tz: Tz = "America/Argentina/Buenos_Aires".parse().unwrap();

    loop {
        let now_tz = Utc::now().with_timezone(&tz);
        let next = next_schedule_time(now_tz);

        let next_utc = next.with_timezone(&Utc);
        let now_utc = Utc::now();
        let dur = next_utc.signed_duration_since(now_utc).to_std().unwrap_or_else(|_| std::time::Duration::from_secs(0));

        let fmt_now = now_tz.format("%Y-%m-%d %H:%M:%S %Z");
        let fmt_next = next.format("%Y-%m-%d %H:%M:%S %Z");
        println!("Ahora (tz): {}; siguiente ejecución: {}", fmt_now, fmt_next);

        // Dormir hasta next
        time::sleep(dur).await;

        // Ejecutar tarea: fetch & save
        println!("Ejecutando fetch & save en {}", next.format("%Y-%m-%d %H:%M:%S %Z"));
        match api::fetch_cotizaciones(None).await {
            Ok(cotizaciones) => {
                if let Err(e) = store::save(cotizaciones) {
                    eprintln!("Error guardando cotizaciones: {}", e);
                } else {
                    println!("Guardado exitoso: {}", Utc::now().format("%Y-%m-%d %H:%M:%S UTC"));
                }
            }
            Err(e) => eprintln!("Error al obtener cotizaciones: {}", e),
        }

        // Comprueba si el usuario envió Ctrl+C para salir; si no, iterar y calcular la próxima fecha
        // (Este ejemplo no interrumpe por señal explícita; el usuario puede detener con Ctrl+C)
    }
}

/// Calcula el próximo DateTime (en la misma zona tz) que caiga en minutos 0,15,30,45,
/// entre horas 10..=16 y de lunes a viernes. Si ahora ya pasó del rango, avanza al siguiente día hábil.
fn next_schedule_time(now: DateTime<Tz>) -> DateTime<Tz> {
    use chrono::Weekday;

    // Rounds up to next quarter hour (0,15,30,45)
    let minute = now.minute();
    let second = now.second();

    // compute the minute bucket
    let mut next_minute_bucket = ((minute / 15) + 1) * 15;
    let mut candidate = now;

    if minute % 15 == 0 && second == 0 {
        // Si estamos exactamente en una marca (ej: :00 y :00s), consideramos la próxima marca
        next_minute_bucket = ((minute / 15) + 1) * 15;
    }

    if next_minute_bucket >= 60 {
        candidate = candidate + chrono::Duration::hours(1);
        next_minute_bucket = 0;
    }

    candidate = candidate
        .with_minute(next_minute_bucket)
        .unwrap()
        .with_second(0)
        .unwrap()
        .with_nanosecond(0)
        .unwrap();

    // Ajustes para horario (10..=16) y días hábiles
    loop {
        let hour = candidate.hour();
        let weekday = candidate.weekday();

        // Excluir sábados y domingos
        if weekday == Weekday::Sat || weekday == Weekday::Sun {
            // Avanzar al siguiente lunes 10:00
            let days_ahead = match weekday {
                Weekday::Sat => 2, // sábado -> lunes
                Weekday::Sun => 1, // domingo -> lunes
                _ => 1,
            };
            candidate = (candidate + Duration::days(days_ahead as i64))
                .with_hour(10)
                .unwrap()
                .with_minute(0)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap();
            continue;
        }

        // Si la hora está antes de 10 -> poner 10:00 (primer bucket 10:00)
        if hour < 10 {
            candidate = candidate
                .with_hour(10)
                .unwrap()
                .with_minute(0)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap();
            // candidate ya en rango
            break;
        }

        // Si la hora está después de 16 -> avanzar al siguiente día hábil a las 10:00
        if hour > 16 || (hour == 16 && candidate.minute() > 45) {
            // avanzar un día
            candidate = (candidate + Duration::days(1))
                .with_hour(10)
                .unwrap()
                .with_minute(0)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap();
            // volver a chequear (posible que sea sábado/domingo)
            continue;
        }

        // Si hora está en 10..=16 y minuto en 0,15,30,45 -> candidate ok
        let m = candidate.minute();
        if m % 15 == 0 && m < 60 {
            break;
        } else {
            // Si por alguna razón no está alineado (por safety), subir al siguiente bucket
            let mut next_bucket = ((m / 15) + 1) * 15;
            if next_bucket >= 60 {
                candidate = candidate + Duration::hours(1);
                next_bucket = 0;
            }
            candidate = candidate
                .with_minute(next_bucket)
                .unwrap()
                .with_second(0)
                .unwrap()
                .with_nanosecond(0)
                .unwrap();
            continue;
        }
    }

    candidate
}
