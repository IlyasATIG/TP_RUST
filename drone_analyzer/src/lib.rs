// src/lib.rs
pub mod parser;
pub mod cli;


use anyhow::{Context, Result};
use pcap::{Activated, Capture};
use std::fs::File;
use std::io::Write;

/// Fonction traitant le flux de paquets
pub fn run_analysis<T: Activated>(mut capture: Capture<T>, args: &cli::Args) -> Result<()> {
    if let Some(ref f) = args.filter {
        capture.filter(f, true).context("Le filtre BPF fourni est invalide")?;
    }

    let mut drone_results = Vec::new();
    let mut processed_count = 0;

    println!("Analyse des trames en cours...");

    while let Ok(packet) = capture.next_packet() {
        if let Some(drone) = parser::parse_packet(&packet.data) {
            println!(
                "[DETECTION] MAC: {} | SSID: {} | ID: {}", 
                drone.mac_address, drone.ssid, drone.drone_id
            );
            drone_results.push(drone);
        }

        processed_count += 1;
        if processed_count >= args.packet_count {
            break;
        }
    }

    save_results(&drone_results, &args.output_file, args.output_format)?;

    println!("\n--- Rapport d'analyse ---");
    println!("Paquets analysés : {}", processed_count);
    println!("Drones identifiés : {}", drone_results.len());
    println!("Résultats exportés dans : {}", args.output_file);
    
    Ok(())
}

/// Sauvegarde la liste des drones détectés dans un fichier au format spécifié.
pub fn save_results(data: &[parser::DroneData], path: &str, format: cli::OutputFormat) -> Result<()> {
    let content = match format {
        cli::OutputFormat::Json => serde_json::to_string_pretty(data)?,
        cli::OutputFormat::Csv => {
            let mut csv = String::from("mac_address,ssid,drone_id,latitude,longitude,altitude\n");
            for d in data {
                csv.push_str(&format!(
                    "{},{},{},{},{},{}\n",
                    d.mac_address, d.ssid, d.drone_id, d.latitude, d.longitude, d.altitude
                ));
            }
            csv
        }
    };

    let mut file = File::create(path).context("Impossible de créer le fichier de sortie")?;
    file.write_all(content.as_bytes())?;
    Ok(())
}