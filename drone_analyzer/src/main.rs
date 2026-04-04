use anyhow::{Context, Result};
use clap::Parser;
use pcap::Capture;

// On importe les modules depuis notre propre librairie !
use drone_analyzer::cli;
use drone_analyzer::run_analysis;

/// Point d'entrée principal du programme.
fn main() -> Result<()> {
    let args = cli::Args::parse();

    // Gestion de l'option --cards
    if args.cards {
        println!("Recherche des interfaces réseau disponibles...");
        let devices = pcap::Device::list().context("Impossible de lister les interfaces réseau")?;
        for device in devices {
            println!(" - {}", device.name);
        }
        return Ok(());
    }

    // Aiguillage
    if let Some(ref path) = args.pcap {
        println!("Mode : Analyse de fichier -> {}", path);
        let cap = Capture::from_file(path).context("Erreur lors de l'ouverture du fichier PCAP")?;
        run_analysis(cap, &args)?;
    } else if let Some(ref iface) = args.interface {
        println!("Mode : Capture en temps réel sur l'interface -> {}", iface);
        
        // --- PARTIE 6 : Ajout du mode Monitor et Promiscuous ---
        let cap = Capture::from_device(iface.as_str())?
            .promisc(true)       // Écoute tout le trafic ambiant
            .immediate_mode(true)
            .open()
            .context("Erreur d'ouverture d'interface. Lancez en Administrateur.")?;
        
        run_analysis(cap, &args)?;
    } else {
        anyhow::bail!("Erreur : Vous devez spécifier une source avec --pcap ou --interface.");
    }

    Ok(())
}