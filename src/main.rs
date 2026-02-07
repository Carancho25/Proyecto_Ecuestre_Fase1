use scraper::{Html, Selector};
use serde::{Serialize};
use std::fs::File;
use std::io::Write;
use chrono::Local;

#[derive(Serialize, Clone)]
struct Registro {
    tipo: String,
    identidad: String,
    fuente: String,
    score: i32,
    fecha: String,
}

#[tokio::main]
async fn main() {
    println!("--- GENERANDO BASE TOTAL Y SUB-ARCHIVOS FILTRADOS ---");

    let rutas = vec![
        "rankings", "calendario-oficial", "institucional/clubes-afiliados",
        "disciplinas/salto/ranking-de-salto", "noticias", "novedades",
        "disciplinas/adiestramiento", "disciplinas/endurance"
    ];

    let mut base_total = Vec::new();
    let selector = Selector::parse("td, th, h3, .column-1, .column-2, .entry-title, li, p").unwrap();
    let fecha_hoy = Local::now().format("%d/%m/%Y").to_string();

    for ruta in rutas {
        if let Ok(resp) = reqwest::get(&format!("https://fedecuarg.com.ar/{}", ruta)).await {
            if let Ok(html) = resp.text().await {
                let doc = Html::parse_document(&html);
                for el in doc.select(&selector) {
                    let texto = el.text().collect::<Vec<_>>().join(" ").trim().replace(",", " ").to_string();
                    
                    if texto.len() > 1 {
                        let texto_low = texto.to_lowercase();
                        
                        // Clasificación de Scoring
                        let (tipo, score) = if texto_low.contains("gran premio") || texto_low.contains("nacional") {
                            ("High-Ticket", 50)
                        } else if texto_low.contains("club") || texto_low.contains("jockey") {
                            ("B2B-Institucion", 30)
                        } else {
                            ("General", 10)
                        };

                        base_total.push(Registro {
                            tipo: tipo.to_string(),
                            identidad: texto,
                            fuente: ruta.to_string(),
                            score,
                            fecha: fecha_hoy.clone(),
                        });
                    }
                }
            }
        }
    }

    // --- 1. GENERAR ARCHIVOS TOTALES (1200+ registros) ---
    let f_json_total = File::create("BASE_TOTAL.json").unwrap();
    serde_json::to_writer_pretty(f_json_total, &base_total).unwrap();

    let mut f_csv_total = File::create("BASE_TOTAL.csv").unwrap();
    writeln!(f_csv_total, "Tipo,Identidad,Fuente,Score,Fecha").unwrap();
    for r in &base_total {
        writeln!(f_csv_total, "{},{},{},{},{}", r.tipo, r.identidad, r.fuente, r.score, r.fecha).unwrap();
    }

    // --- 2. GENERAR SUB-ARCHIVOS FILTRADOS (Solo Score > 10) ---
    let base_filtrada: Vec<Registro> = base_total.iter()
        .filter(|r| r.score > 10)
        .cloned()
        .collect();

    let f_json_filt = File::create("LEADS_CALIFICADOS.json").unwrap();
    serde_json::to_writer_pretty(f_json_filt, &base_filtrada).unwrap();

    let mut f_csv_filt = File::create("LEADS_CALIFICADOS.csv").unwrap();
    writeln!(f_csv_filt, "Tipo,Identidad,Fuente,Score,Fecha").unwrap();
    for r in &base_filtrada {
        writeln!(f_csv_filt, "{},{},{},{},{}", r.tipo, r.identidad, r.fuente, r.score, r.fecha).unwrap();
    }

    println!("--------------------------------------------------");
    println!("¡MISIÓN CUMPLIDA!");
    println!("Total en BASE_TOTAL: {} registros", base_total.len());
    println!("Total en LEADS_CALIFICADOS: {} registros", base_filtrada.len());
    println!("--------------------------------------------------");
}