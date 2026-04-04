use serde::Serialize;

/// Structure contenant les informations extraites d'une trame de drone.
#[derive(Serialize, Debug, Default, Clone)]
pub struct DroneData {
    pub mac_address: String,
    pub ssid: String,
    pub drone_id: String,
    pub latitude: f64,
    pub longitude: f64,
    pub altitude: i32,
}

/// Analyse les octets bruts d'un paquet WiFi.
pub fn parse_packet(data: &[u8]) -> Option<DroneData> {
    // 1. Taille du header Radiotap (Octets 2-3)
    if data.len() < 4 { return None; }
    let rt_len = u16::from_le_bytes([data[2], data[3]]) as usize;

    // Vérification du type Beacon (0x80)
    let dot11_idx = rt_len;
    if data.len() <= dot11_idx || data[dot11_idx] != 0x80 { return None; }

    let mut info = DroneData::default();

    // Extraction de l'adresse MAC Source (Offset + 10 sur 6 octets)
    if data.len() >= dot11_idx + 16 {
        info.mac_address = data[dot11_idx + 10..dot11_idx + 16]
            .iter()
            .map(|b| format!("{:02X}", b))
            .collect::<Vec<_>>()
            .join(":");
    }

    // Parcours des TLV (Commence après Header 802.11 (24) + Management Fixed (12))
    let mut cursor = dot11_idx + 24 + 12;
    while cursor + 2 <= data.len() {
        let t = data[cursor];
        let l = data[cursor + 1] as usize;
        let tlv_end = cursor + 2 + l;

        if tlv_end > data.len() { break; }
        let v = &data[cursor + 2..tlv_end];

        match t {
            0x00 => info.ssid = String::from_utf8_lossy(v).to_string(),
            0xDD => extract_drone_info(v, &mut info), // Vendor Specific
            _ => (),
        }
        cursor = tlv_end;
    }

    // On ne retourne l'info que si c'est un drone (SSID contenant "Drone" ou ID présent)
    if !info.drone_id.is_empty() || info.ssid.to_lowercase().contains("drone") {
        Some(info)
    } else {
        None
    }
}

/// Extrait les détails spécifiques au DroneID dans le tag Vendor Specific.
fn extract_drone_info(tag_value: &[u8], info: &mut DroneData) {
    // 1. Vérification de la signature (OUI) : 6A:5C:35
    // tag_value contient les données JUSTE APRÈS le Type (0xDD) et Length
    if tag_value.len() < 3 || tag_value[0..3] != [0x6a, 0x5c, 0x35] {
        return; // Ce n'est pas une trame drone réglementaire française, on abandonne.
    }

// 2. Extraction de l'ID du drone (Le texte "000 ENSEAT...")
    // Le texte commence à l'octet 9 et fait 30 caractères (jusqu'à 39)
    if tag_value.len() >= 39 { 
        info.drone_id = String::from_utf8_lossy(&tag_value[9..39])
            .trim_matches(char::from(0))
            .trim()
            .to_string();
    }

    // 3. Extraction de la position (Latitude / Longitude)
    // La Lat est aux octets 41 à 44. La Lon aux octets 47 à 50.
    if tag_value.len() >= 51 {
        let lat_bytes: [u8; 4] = tag_value[41..45].try_into().unwrap_or([0, 0, 0, 0]);
        let lon_bytes: [u8; 4] = tag_value[47..51].try_into().unwrap_or([0, 0, 0, 0]);
        
        info.latitude = i32::from_le_bytes(lat_bytes) as f64 / 100_000.0;
        info.longitude = i32::from_le_bytes(lon_bytes) as f64 / 100_000.0;
    }
}