use tp1_fat32::*;

/// # Structure globale d'un système FAT32
/// 
/// ```text
/// ┌─────────────────────────────────┐
/// │   Reserved Area (Boot Sector)   │ ← Secteurs réservés (32 secteurs)
/// ├─────────────────────────────────┤
/// │          FAT #1                 │ ← Première copie de la FAT
/// ├─────────────────────────────────┤
/// │          FAT #2                 │ ← Deuxième copie (backup)
/// ├─────────────────────────────────┤
/// │       Data Area                 │ ← Zone de données (clusters)
/// │   (clusters 2, 3, 4, ...)       │
/// └─────────────────────────────────┘
/// ```


fn main() {
    let img = include_bytes!("../test_image/fat32.img");
    
    // Initialisation via la fonction (gère maintenant Option)
    let (_head_boot_sector, _fat16_boot_sector, _fat32_boot_sector) = match initialize_fat32(img) {
        Some(data) => data,
        None => {
            eprintln!("Erreur lors du parsing de l'image");
            return;
        }
    };
    
    // HEADBOOTSECTOR
    let _bytes_per_sector_value: u16 = u16::from_le_bytes(_head_boot_sector.bytes_per_sector);
    let _sectors_cluster_value: u8 = _head_boot_sector.sectors_cluster[0];
    let _reserved_sectors_value: u16 = u16::from_le_bytes(_head_boot_sector.reserved_sectors);
    let _num_fats_value: u8 = _head_boot_sector.num_fats[0];
    
    // FAT16
    let _root_entries_fat16_value: u16 = u16::from_le_bytes(_fat16_boot_sector.root_entries);
    let _total_sectors_fat16_value: u16 = u16::from_le_bytes(_fat16_boot_sector.total_sectors);
    let _sectors_per_fat_fat16_value: u16 = u16::from_le_bytes(_fat16_boot_sector.sectors_per_fat);
    let _sectors_per_track_fat16_value: u16 = u16::from_le_bytes(_fat16_boot_sector.sectors_per_track);
    let _num_heads_fat16_value: u16 = u16::from_le_bytes(_fat16_boot_sector.num_heads);
    let _hidden_sectors_fat16_value: u32 = u32::from_le_bytes(_fat16_boot_sector.hidden_sectors);
    
    // FAT32
    let _total_sectors_fat32_value: u32 = u32::from_le_bytes(_fat32_boot_sector.total_sectors);
    let _sectors_per_fat_fat32_value: u32 = u32::from_le_bytes(_fat32_boot_sector.sectors_per_fat);
    let _extended_flags_fat32_value: u16 = u16::from_le_bytes(_fat32_boot_sector.extended_flags);
    let _fs_version_fat32_value: u16 = u16::from_le_bytes(_fat32_boot_sector.fs_version);
    let _root_cluster_fat32_value: u32 = u32::from_le_bytes(_fat32_boot_sector.root_cluster);
    let _fsinfo_sector_fat32_value: u16 = u16::from_le_bytes(_fat32_boot_sector.fsinfo_sector);
    let _backup_boot_sector_fat32_value: u16 = u16::from_le_bytes(_fat32_boot_sector.backup_boot_sector);

    // === HEADBOOTSECTOR ===
    println!("\n=== HEAD BOOT SECTOR ===");
    println!("Bytes par secteur : {}", _bytes_per_sector_value);
    println!("Secteurs par cluster : {}", _sectors_cluster_value);
    println!("Secteurs réservés : {}", _reserved_sectors_value);
    println!("Nombre de FATs : {}", _num_fats_value);
    
    // === FAT16 ===
    println!("\n=== FAT16 INFO ===");
    println!("Root entries : {}", _root_entries_fat16_value);
    println!("Total sectors (FAT16) : {}", _total_sectors_fat16_value);
    println!("Media descriptor : 0x{:02X}", _fat16_boot_sector.media_descriptor[0]);
    println!("Sectors per FAT (FAT16) : {}", _sectors_per_fat_fat16_value);
    println!("Sectors per track : {}", _sectors_per_track_fat16_value);
    println!("Number of heads : {}", _num_heads_fat16_value);
    println!("Hidden sectors : {}", _hidden_sectors_fat16_value);
    
    // === FAT32 ===
    println!("\n=== FAT32 INFO ===");
    println!("Total sectors (FAT32) : {}", _total_sectors_fat32_value);
    println!("Sectors per FAT (FAT32) : {}", _sectors_per_fat_fat32_value);
    println!("Extended flags : 0x{:04X}", _extended_flags_fat32_value);
    println!("FS version : {}", _fs_version_fat32_value);
    println!("Root cluster : {}", _root_cluster_fat32_value);
    println!("FSInfo sector : {}", _fsinfo_sector_fat32_value);
    println!("Backup boot sector : {}", _backup_boot_sector_fat32_value);
    
    // === CALCULS ===
    println!("\n=== CALCULS ===");
    println!("FAT offset: {} bytes", calculate_fat_offset(&_head_boot_sector));
    println!("Data offset: {} bytes", calculate_data_offset(&_head_boot_sector, &_fat32_boot_sector));
    println!("Cluster size: {} bytes", calculate_cluster_size(&_head_boot_sector));
    println!("Disk size: {} bytes", calculate_disk_size(&_head_boot_sector, &_fat32_boot_sector));
    
    // Gestion de l'Option pour calculate_cluster_offset
    if let Some(offset) = calculate_cluster_offset(&_head_boot_sector, &_fat32_boot_sector, 2) {
        println!("Root cluster (2) offset: {} bytes", offset);
    }

    // === LISTER LES FICHIERS ===
    
    // Utiliser Option pour calculate_cluster_offset
    if let Some(cluster_offset) = calculate_cluster_offset(&_head_boot_sector, &_fat32_boot_sector, _root_cluster_fat32_value) {
        let cluster_size = calculate_cluster_size(&_head_boot_sector) as usize;
        let root_data = &img[cluster_offset as usize..(cluster_offset as usize + cluster_size)];
        
        println!("\n=== CONTENU DU CLUSTER RACINE ===");
        println!("Premiers 128 bytes : {:02X?}", &root_data[0..128]);

        println!("\n=== FICHIERS DANS LE RÉPERTOIRE RACINE ===");

        for i in (0..root_data.len()).step_by(32) {
            if i + 32 > root_data.len() {
                break;
            }
            
            let entry_data = &root_data[i..i+32];
            
            // Ignorer les entrées spéciales
            if entry_data[0] == 0x00 { break; }
            if entry_data[0] == 0xE5 { continue; }
            if entry_data[0] == 0x2E { continue; }
            
            // Utiliser Option pour parse_directory_entry
            if let Some(entry) = parse_directory_entry(entry_data) {
                // Ignorer le volume label (attribut 0x08)
                if entry.attributes == 0x08 {
                    continue;
                }
                
                // Calculer le cluster
                let cluster_high = u16::from_le_bytes(entry.first_cluster_high) as u32;
                let cluster_low = u16::from_le_bytes(entry.first_cluster_low) as u32;
                let first_cluster = (cluster_high << 16) | cluster_low;
                
                // Taille
                let file_size = u32::from_le_bytes(entry.file_size);
                
                // Nom
                let name = String::from_utf8_lossy(&entry.name);
                
                // Type
                let file_type = if entry.attributes & 0x10 != 0 {
                    " DOSSIER"
                } else {
                    " FICHIER"
                };
                
                println!("{} : {} (cluster: {}, taille: {} bytes)", 
                         file_type, name.trim(), first_cluster, file_size);
            }
        }
    } else {
        eprintln!(" Cluster invalide");
    }
}
