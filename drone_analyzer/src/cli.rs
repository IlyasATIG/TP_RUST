use clap::{Parser, ValueEnum};

/// Formats de sortie disponibles pour les résultats.
#[derive(Copy, Clone, PartialEq, Eq, ValueEnum, Debug)]
pub enum OutputFormat {
    Json,
    Csv,
}

/// Arguments de ligne de commande pour l'analyseur de drones.
#[derive(Parser, Debug)]
#[command(author, version, about)]
pub struct Args {
    /// Fichier PCAP à analyser
    #[arg(short, long, conflicts_with = "interface")]
    pub pcap: Option<String>,

    /// Interface réseau pour capture live (ex: wlan0)
    #[arg(short, long, conflicts_with = "pcap")]
    pub interface: Option<String>,

    /// Affiche les interfaces réseau disponibles
    #[arg(short, long)]
    pub cards: bool,

    /// Filtre de capture BPF (ex: "wlan type mgt subtype beacon")
    #[arg(short, long)]
    pub filter: Option<String>,

    /// Nombre de paquets à capturer (par défaut 10)
    #[arg(long, default_value_t = 10)]
    pub packet_count: u32,

    /// Format de sortie des données
    #[arg(long, value_enum, default_value_t = OutputFormat::Json)]
    pub output_format: OutputFormat,

    /// Nom du fichier de sortie
    #[arg(long, default_value = "results.json")]
    pub output_file: String,
}