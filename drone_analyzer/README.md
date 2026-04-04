# Analyseur de Trames DroneID (Rust)

Ce projet est un outil développé en Rust permettant de capturer et d'analyser les trames Wi-Fi (Beacon) émises par les drones, conformément à la réglementation française (arrêté fixant les caractéristiques du signalement électronique).

## Partie 1 : Interface en Ligne de Commande (CLI)
Le programme utilise la librairie `clap` pour proposer une interface complète et documentée.

**Menu d'aide généré :**
```text
Arguments de ligne de commande pour l'analyseur de drones

Usage: drone_analyzer.exe [OPTIONS]

Options:
  -p, --pcap <PCAP>                    Fichier PCAP à analyser
  -i, --interface <INTERFACE>          Interface réseau pour capture live (ex: wlan0)
  -c, --cards                          Affiche les interfaces réseau disponibles
  -f, --filter <FILTER>                Filtre de capture BPF (ex: "wlan type mgt subtype beacon")
      --packet-count <PACKET_COUNT>    Nombre de paquets à capturer (par défaut 10) [default: 10]
      --output-format <OUTPUT_FORMAT>  Format de sortie des données [default: json] [possible values: json, csv]
      --output-file <OUTPUT_FILE>      Nom du fichier de sortie [default: results.json]
  -h, --help                           Print help
  -V, --version                        Print version 


PS C:\Users\ilyas\TP1\drone_analyzer> cargo run -- --pcap capture-23-05-08-ttgo.pcapng --output-format json --output-file mes_resultats.json
    Finished `dev` profile [unoptimized + debuginfo] target(s) in 0.34s
     Running `target\debug\drone_analyzer.exe --pcap capture-23-05-08-ttgo.pcapng --output-format json --output-file mes_resultats.json`
Mode : Analyse de fichier -> capture-23-05-08-ttgo.pcapng
Analyse des trames en cours...
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE
[DETECTION] MAC: 24:62:AB:DD:B0:BD | SSID: THESEUS_DAO_1 | ID: 000ENSEATHE

--- Rapport d'analyse ---
Paquets analysés : 10
Drones identifiés : 9
Résultats exportés dans : mes_resultats.json



## Partie 2 : Analyse Wireshark (Fichier PCAP)

Avant de développer l'extracteur en Rust, nous avons analysé le fichier `capture-23-05-08-ttgo.pcapng` via Wireshark afin d'identifier la structure des trames DroneID imposées par la législation française.

![Analyse de la trame DroneID](wireshark_analysis.png)

**Résultats de l'investigation :**
* **Filtre utilisé :** `wlan.fc.type_subtype == 8` (Trames de type Management / Beacon).
* **Localisation des données :** Les informations de télémétrie du drone se trouvent dans la partie `802.11 Wireless Management`, spécifiquement dans le **Tag 221 (Vendor Specific / 0xDD)**.
* **Identification du protocole :** La trame est certifiée conforme à l'arrêté français grâce à son OUI (Organizationally Unique Identifier) qui vaut `6a:5c:35` (attribué au SGDSN).
* **Structure du Payload :** À l'intérieur de ce Tag, nous avons identifié la présence :
  * D'un identifiant unique de 30 octets (ex: `000 ENS EATHESEUS20230000000001`).
  * De la latitude, longitude, et des altitudes (AMSL et AGL) codées dans les octets suivants.

Ces offsets et l'OUI `6a:5c:35` serviront de base pour le développement du module de parsing (`parser.rs`) dans la Partie 3.


## Architecture du projet (Partie 5)
Le projet a été refactorisé pour séparer la logique d'analyse du point d'entrée CLI. 
Le moteur d'analyse est encapsulé dans une librairie (`src/lib.rs`), ce qui permet à `main.rs` de rester léger et de simplement orchestrer les E/S (Fichiers ou Carte réseau).

## Capture en Temps Réel (Partie 6)
Le programme intègre la capture en direct via `libpcap/Npcap`.

**Exemple d'utilisation :**
```bash
cargo run -- --interface "\Device\NPF_{TON_ID}" --filter "wlan type mgt subtype beacon" --packet-count 50