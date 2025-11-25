#![no_std]

/// # Organisation du Boot Sector (Head)
/// 
/// | Offset | Taille | Nom Champ         | Valeur Exemple | Description                                    |
/// |--------|--------|-------------------|----------------|------------------------------------------------|
/// | 0-2    | 3 B    | jump              | JMP + NOP      | Instructions de saut vers le code de boot      |
/// | 3-10   | 8 B    | oem_name          | "mkfs.fat"     | Nom du programme qui a formaté le disque       |
/// | 11-12  | 2 B    | bytes_per_sector  | 512            | Taille d'un secteur en bytes (little-endian)   |
/// | 13     | 1 B    | sectors_cluster   | 1              | Nombre de secteurs par cluster                 |
/// | 14-15  | 2 B    | reserved_sectors  | 32             | Nombre de secteurs réservés avant les FAT      |
/// | 16     | 1 B    | num_fats          | 2              | Nombre de tables FAT (toujours 2)              |
pub struct HeadBootSector {
    pub jump: [u8; 3],
    pub oem_name: [u8; 8],
    pub bytes_per_sector: [u8; 2],
    pub sectors_cluster: [u8; 1],
    pub reserved_sectors: [u8; 2],
    pub num_fats: [u8; 1],
}

/// # Champs FAT16 du Boot Sector
/// 
/// Ces champs suivent immédiatement après `HeadBootSector` (offset 17+)
/// 
/// | Offset | Taille | Nom Champ         | Valeur Exemple | Description                                    |
/// |--------|--------|-------------------|----------------|------------------------------------------------|
/// | 17-18  | 2 B    | root_entries      | 512            | Nombre d'entrées dans le répertoire racine     |
/// | 19-20  | 2 B    | total_sectors     | 0              | Nombre total de secteurs (0 si > 65535)        |
/// | 21     | 1 B    | media_descriptor  | 0xF8           | Type de média (0xF8 = disque dur)              |
/// | 22-23  | 2 B    | sectors_per_fat   | 0              | Secteurs par FAT (0 en FAT32, voir FAT32)      |
/// | 24-25  | 2 B    | sectors_per_track | 63             | Secteurs par piste (géométrie CHS)             |
/// | 26-27  | 2 B    | num_heads         | 255            | Nombre de têtes de lecture (géométrie CHS)     |
/// | 28-31  | 4 B    | hidden_sectors    | 0              | Nombre de secteurs cachés avant la partition   |
pub struct FAT16 {
    pub root_entries: [u8; 2],
    pub total_sectors: [u8; 2],
    pub media_descriptor: [u8; 1],
    pub sectors_per_fat: [u8; 2],
    pub sectors_per_track: [u8; 2],
    pub num_heads: [u8; 2],
    pub hidden_sectors: [u8; 4],
}

/// # Champs FAT32 du Boot Sector
/// 
/// Ces champs sont spécifiques à FAT32 et suivent les champs FAT16 (offset 32+)
/// 
/// | Offset | Taille | Nom Champ           | Valeur Exemple | Description                                    |
/// |--------|--------|---------------------|----------------|------------------------------------------------|
/// | 32-35  | 4 B    | total_sectors       | 1024000        | Nombre total de secteurs (utilisé si > 65535)  |
/// | 36-39  | 4 B    | sectors_per_fat     | 504            | Nombre de secteurs par FAT (version FAT32)     |
/// | 40-41  | 2 B    | extended_flags      | 0x0000         | Flags étendus (miroir FAT, FAT active)         |
/// | 42-43  | 2 B    | fs_version          | 0x0000         | Version du système de fichiers (0.0)           |
/// | 44-47  | 4 B    | root_cluster        | 2              | Cluster de départ du répertoire racine         |
/// | 48-49  | 2 B    | fsinfo_sector       | 1              | Numéro du secteur FSInfo                       |
/// | 50-51  | 2 B    | backup_boot_sector  | 6              | Numéro du secteur de backup du boot sector     |
/// | 52-62  | 11 B   | reserve             | 0x00...        | Réservé (doit être à zéro)                     |
pub struct FAT32 {
    pub total_sectors: [u8; 4],
    pub sectors_per_fat: [u8; 4],
    pub extended_flags: [u8; 2],
    pub fs_version: [u8; 2],
    pub root_cluster: [u8; 4],
    pub fsinfo_sector: [u8; 2],
    pub backup_boot_sector: [u8; 2],
    pub reserve: [u8; 11],
}

/// # Structure d'une entrée de répertoire FAT32 (32 bytes)
/// 
/// | Offset | Champ                    | Taille | Description                                      |
/// |--------|--------------------------|--------|--------------------------------------------------|
/// | 0-10   | name                     | 11 B   | Nom au format 8.3 (ex: "TEST    TXT")            |
/// | 11     | attributes               | 1 B    | Attributs (0x10=dir, 0x20=fichier, 0x08=volume)  |
/// | 12     | nt_reserved              | 1 B    | Réservé pour Windows NT (toujours 0x00)          |
/// | 13     | creation_time_tenth      | 1 B    | Dixièmes de seconde de création (0-199)          |
/// | 14-15  | creation_time            | 2 B    | Heure de création (format FAT)                   |
/// | 16-17  | creation_date            | 2 B    | Date de création (format FAT)                    |
/// | 18-19  | last_access_date         | 2 B    | Date du dernier accès (format FAT)               |
/// | 20-21  | first_cluster_high       | 2 B    | Bits hauts du cluster de départ (16-31)          |
/// | 22-23  | last_modification_time   | 2 B    | Heure de dernière modification (format FAT)      |
/// | 24-25  | last_modification_date   | 2 B    | Date de dernière modification (format FAT)       |
/// | 26-27  | first_cluster_low        | 2 B    | Bits bas du cluster de départ (0-15)             |
/// | 28-31  | file_size                | 4 B    | Taille du fichier en bytes                       |
/// 
pub struct DirectoryEntry {
    pub name: [u8; 11],                    // 0-10
    pub attributes: u8,                     // 11
    pub nt_reserved: u8,                    // 12
    pub creation_time_tenth: u8,            // 13
    pub creation_time: [u8; 2],             // 14-15
    pub creation_date: [u8; 2],             // 16-17
    pub last_access_date: [u8; 2],          // 18-19
    pub first_cluster_high: [u8; 2],        // 20-21
    pub last_modification_time: [u8; 2],    // 22-23
    pub last_modification_date: [u8; 2],    // 24-25
    pub first_cluster_low: [u8; 2],         // 26-27
    pub file_size: [u8; 4],                 // 28-31
}

/// Initialise les structures FAT32 depuis une image disque
/// 
/// # Arguments
/// * `img` - Slice de bytes contenant l'image du disque
/// 
/// # Retour
/// * `Some((HeadBootSector, FAT16, FAT32))` si le parsing réussit
/// * `None` si l'image est trop petite ou invalide
/// 
/// # Safety
/// Cette fonction vérifie que l'image fait au moins 63 bytes avant de parser.
/// Les conversions de slices en arrays utilisent `try_into()` qui retourne `None`
/// en cas d'échec, évitant tout accès hors limites.
pub fn initialize_fat32(img: &[u8]) -> Option<(HeadBootSector, FAT16, FAT32)> {
    if img.len() < 63 {
        return None;
    }
    
    let head_boot_sector = HeadBootSector {
        jump: img[0..3].try_into().ok()?,
        oem_name: img[3..11].try_into().ok()?,
        bytes_per_sector: img[11..13].try_into().ok()?,
        sectors_cluster: [img[13]],
        reserved_sectors: img[14..16].try_into().ok()?,
        num_fats: [img[16]],
    };
    
    let fat16_boot_sector = FAT16 {
        root_entries: img[17..19].try_into().ok()?,
        total_sectors: img[19..21].try_into().ok()?,
        media_descriptor: [img[21]],
        sectors_per_fat: img[22..24].try_into().ok()?,
        sectors_per_track: img[24..26].try_into().ok()?,
        num_heads: img[26..28].try_into().ok()?,
        hidden_sectors: img[28..32].try_into().ok()?,
    };
    
    let fat32_boot_sector = FAT32 {
        total_sectors: img[32..36].try_into().ok()?,
        sectors_per_fat: img[36..40].try_into().ok()?,
        extended_flags: img[40..42].try_into().ok()?,
        fs_version: img[42..44].try_into().ok()?,
        root_cluster: img[44..48].try_into().ok()?,
        fsinfo_sector: img[48..50].try_into().ok()?,
        backup_boot_sector: img[50..52].try_into().ok()?,
        reserve: img[52..63].try_into().ok()?,
    };
    
    Some((head_boot_sector, fat16_boot_sector, fat32_boot_sector))
}

/// Calcule la position du début de la FAT #1 (en bytes depuis le début du disque)
/// 
/// # Formule
/// ```text
/// fat_offset = reserved_sectors × bytes_per_sector
/// ```
/// 
/// # Exemple
/// ```text
/// 32 secteurs réservés × 512 bytes/secteur = 16384 bytes
/// ```
pub fn calculate_fat_offset(head: &HeadBootSector) -> u32 {
    let reserved_sectors = u16::from_le_bytes(head.reserved_sectors) as u32;
    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u32;
    
    reserved_sectors * bytes_per_sector
}

/// Calcule la position du début de la zone de données (en bytes depuis le début du disque)
/// 
/// # Formule
/// ```text
/// data_offset = reserved_sectors × bytes_per_sector 
///             + (num_fats × sectors_per_fat × bytes_per_sector)
/// ```
/// 
/// # Exemple
/// ```text
/// 32 × 512 + (2 × 504 × 512)
/// = 16384 + 516096 
/// = 532480 bytes
/// ```
pub fn calculate_data_offset(head: &HeadBootSector, fat32: &FAT32) -> u32 {
    let reserved_sectors = u16::from_le_bytes(head.reserved_sectors) as u32;
    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u32;
    let num_fats = head.num_fats[0] as u32;
    let sectors_per_fat = u32::from_le_bytes(fat32.sectors_per_fat);
    
    reserved_sectors * bytes_per_sector + (num_fats * sectors_per_fat * bytes_per_sector)
}

/// Calcule la position d'un cluster N (en bytes depuis le début du disque)
/// 
/// # Formule
/// ```text
/// cluster_offset = data_offset + ((cluster_num - 2) × sectors_per_cluster × bytes_per_sector)
/// ```
/// 
/// **Important :** Les clusters commencent à 2 (pas à 0) !
/// - Clusters 0 et 1 : réservés pour les métadonnées
/// - Cluster 2 : premier cluster physique de données
/// 
/// # Exemple
/// ```text
/// Cluster 2 : 532480 + ((2 - 2) × 1 × 512) = 532480 bytes
/// Cluster 3 : 532480 + ((3 - 2) × 1 × 512) = 533504 bytes
/// ```
/// 
/// # Retour
/// * `Some(offset)` si le cluster est valide (≥ 2)
/// * `None` si le cluster est < 2
/// 
/// # Safety
/// Cette fonction vérifie que `cluster_num >= 2` avant de calculer l'offset,
/// car les clusters 0 et 1 n'existent pas physiquement sur le disque.
pub fn calculate_cluster_offset(head: &HeadBootSector, fat32: &FAT32, cluster_num: u32) -> Option<u32> {
    if cluster_num < 2 {
        return None;
    }
    
    let data_offset = calculate_data_offset(head, fat32);
    let sectors_per_cluster = head.sectors_cluster[0] as u32;
    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u32;
    
    Some(data_offset + ((cluster_num - 2) * sectors_per_cluster * bytes_per_sector))
}

/// Calcule la taille d'un cluster (en bytes)
/// 
/// # Formule
/// ```text
/// cluster_size = sectors_per_cluster × bytes_per_sector
/// ```
/// 
/// # Exemple
/// ```text
/// 1 secteur × 512 bytes = 512 bytes
/// ```
pub fn calculate_cluster_size(head: &HeadBootSector) -> u32 {
    let sectors_per_cluster = head.sectors_cluster[0] as u32;
    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u32;
    
    sectors_per_cluster * bytes_per_sector
}

/// Calcule la position d'une entrée FAT pour le cluster N (en bytes depuis le début du disque)
/// 
/// # Formule
/// ```text
/// fat_entry_offset = fat_offset + (cluster_num × 4)
/// ```
/// 
/// **💡 Pourquoi × 4 ?**  
/// En FAT32, chaque entrée fait **32 bits = 4 bytes**
/// 
/// # Exemple
/// ```text
/// Entrée du cluster 2 : 16384 + (2 × 4) = 16392 bytes
/// Entrée du cluster 3 : 16384 + (3 × 4) = 16396 bytes
/// ```
/// 
/// Ces entrées contiennent :
/// - Le numéro du cluster suivant (pour les fichiers fragmentés)
/// - `0x0FFFFFFF` si c'est le dernier cluster du fichier
pub fn calculate_fat_entry_offset(head: &HeadBootSector, cluster_num: u32) -> u32 {
    let fat_offset = calculate_fat_offset(head);
    
    fat_offset + (cluster_num * 4)
}

/// Calcule la taille totale du disque (en bytes)
/// 
/// # Formule
/// ```text
/// disk_size = total_sectors × bytes_per_sector
/// ```
pub fn calculate_disk_size(head: &HeadBootSector, fat32: &FAT32) -> u64 {
    let total_sectors = u32::from_le_bytes(fat32.total_sectors) as u64;
    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u64;
    
    total_sectors * bytes_per_sector
}

/// Parse une entrée de répertoire FAT32 depuis 32 bytes de données brutes
/// 
/// # Vérifications
/// - Vérifie que `data` fait au moins 32 bytes
/// - Extrait les champs selon le layout FAT32 standard
/// 
/// # Arguments
/// * `data` - Slice de 32 bytes contenant l'entrée
/// 
/// # Retour
/// * `Some(DirectoryEntry)` si le parsing réussit
/// * `None` si les données sont invalides ou trop courtes
/// 
/// # Exemple
/// ```text
/// Pour un fichier "TEST.TXT" de 1024 bytes au cluster 5 :
/// 
/// Bytes 0-10  : "TEST    TXT" (nom au format 8.3)
/// Byte  11    : 0x20 (attribut fichier)
/// Bytes 20-21 : 0x0000 (cluster high = 0)
/// Bytes 26-27 : 0x0005 (cluster low = 5)
/// Bytes 28-31 : 0x00000400 (taille = 1024)
/// ```
/// 
/// # Safety
/// Cette fonction vérifie que `data` fait au moins 32 bytes avant de parser.
/// Toutes les conversions utilisent `try_into()` pour éviter les panics.
pub fn parse_directory_entry(data: &[u8]) -> Option<DirectoryEntry> {
    if data.len() < 32 {
        return None;
    }
    
    Some(DirectoryEntry {
        name: data[0..11].try_into().ok()?,
        attributes: data[11],
        nt_reserved: data[12],
        creation_time_tenth: data[13],
        creation_time: data[14..16].try_into().ok()?,
        creation_date: data[16..18].try_into().ok()?,
        last_access_date: data[18..20].try_into().ok()?,
        first_cluster_high: data[20..22].try_into().ok()?,
        last_modification_time: data[22..24].try_into().ok()?,
        last_modification_date: data[24..26].try_into().ok()?,
        first_cluster_low: data[26..28].try_into().ok()?,
        file_size: data[28..32].try_into().ok()?,
    })
}

#[cfg(test)]
mod tests;
