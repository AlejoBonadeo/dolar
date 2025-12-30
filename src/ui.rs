use crate::model::Cotizacion;
use colored::*;
use prettytable::{Cell, Row, Table};

pub fn render(cotizaciones: &[Cotizacion]) {
    println!("{}", "╔════════════════════════════════════════╗".bright_blue());
    println!("{} {}", "DÓLAR — Cotizaciones".bright_white().bold(), "(via DolarAPI)".dimmed());
    println!("{}", "╚════════════════════════════════════════╝".bright_blue());
    println!();

    let mut table = Table::new();
    table.add_row(Row::new(vec![
        Cell::new("Casa"),
        Cell::new("Nombre"),
        Cell::new("Compra"),
        Cell::new("Venta"),
        Cell::new("Últ. actualización"),
    ]));

    for c in cotizaciones {
        let compra_s = format!("{:.2}", c.compra);
        let venta_s = format!("{:.2}", c.venta);

        let venta_colored = if c.venta >= c.compra {
            venta_s.green().bold()
        } else {
            venta_s.red().bold()
        };

        table.add_row(Row::new(vec![
            Cell::new(&c.casa),
            Cell::new(&c.nombre),
            Cell::new(&compra_s),
            Cell::new(&venta_colored.to_string()),
            Cell::new(&c.fecha_actualizacion),
        ]));
    }

    table.printstd();
}
