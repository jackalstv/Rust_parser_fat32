//! # Tests unitaires pour le parsing FAT32
//! 
//! Ce module contient les tests pour vérifier que le parsing des structures
//! FAT32 fonctionne correctement, avec des valeurs réalistes extraites d'une
//! vraie image FAT32.

#[cfg(test)]
mod tests {
    use crate::*;

    /// # Test : Parsing complet d'un boot sector FAT32 valide
    /// 
    /// Ce test vérifie que `initialize_fat32` parse correctement tous les champs
    /// d'un boot sector réaliste (valeurs typiques d'une image FAT32 de 512 MB).
    #[test]
    fn test_initialize_fat32_valid() {
        // Image minimale avec un boot sector valide (63 bytes)
        let mut img = [0u8; 63];
        
        // === HEAD BOOT SECTOR ===
        // Jump instruction (3 bytes)
        img[0..3].copy_from_slice(&[0xEB, 0x58, 0x90]);
        
        // OEM Name (8 bytes) - "mkfs.fat"
        img[3..11].copy_from_slice(b"mkfs.fat");
        
        // Bytes per sector = 512 (little-endian)
        img[11..13].copy_from_slice(&512u16.to_le_bytes());
        
        // Sectors per cluster = 1
        img[13] = 1;
        
        // Reserved sectors = 32
        img[14..16].copy_from_slice(&32u16.to_le_bytes());
        
        // Number of FATs = 2
        img[16] = 2;
        
        // === FAT16 SECTION ===
        // Root entries = 0 (pas utilisé en FAT32)
        img[17..19].copy_from_slice(&0u16.to_le_bytes());
        
        // Total sectors (FAT16) = 0 (on utilise FAT32)
        img[19..21].copy_from_slice(&0u16.to_le_bytes());
        
        // Media descriptor = 0xF8 (disque dur)
        img[21] = 0xF8;
        
        // Sectors per FAT (FAT16) = 0 (on utilise FAT32)
        img[22..24].copy_from_slice(&0u16.to_le_bytes());
        
        // Sectors per track = 63
        img[24..26].copy_from_slice(&63u16.to_le_bytes());
        
        // Number of heads = 255
        img[26..28].copy_from_slice(&255u16.to_le_bytes());
        
        // Hidden sectors = 0
        img[28..32].copy_from_slice(&0u32.to_le_bytes());
        
        // === FAT32 SECTION ===
        // Total sectors = 1024000
        img[32..36].copy_from_slice(&1024000u32.to_le_bytes());
        
        // Sectors per FAT = 504
        img[36..40].copy_from_slice(&504u32.to_le_bytes());
        
        // Extended flags = 0x0000
        img[40..42].copy_from_slice(&0u16.to_le_bytes());
        
        // FS Version = 0x0000
        img[42..44].copy_from_slice(&0u16.to_le_bytes());
        
        // Root cluster = 2
        img[44..48].copy_from_slice(&2u32.to_le_bytes());
        
        // FSInfo sector = 1
        img[48..50].copy_from_slice(&1u16.to_le_bytes());
        
        // Backup boot sector = 6
        img[50..52].copy_from_slice(&6u16.to_le_bytes());
        
        // Reserved (11 bytes) - déjà à zéro
        
        // Parsing
        let result = initialize_fat32(&img);
        assert!(result.is_some(), "Le parsing devrait réussir avec une image valide");
        
        let (head, fat16, fat32) = result.unwrap();
        
        // Vérifications HEAD
        assert_eq!(u16::from_le_bytes(head.bytes_per_sector), 512);
        assert_eq!(head.sectors_cluster[0], 1);
        assert_eq!(u16::from_le_bytes(head.reserved_sectors), 32);
        assert_eq!(head.num_fats[0], 2);
        
        // Vérifications FAT16
        assert_eq!(u16::from_le_bytes(fat16.root_entries), 0);
        assert_eq!(fat16.media_descriptor[0], 0xF8);
        assert_eq!(u16::from_le_bytes(fat16.sectors_per_track), 63);
        assert_eq!(u16::from_le_bytes(fat16.num_heads), 255);
        
        // Vérifications FAT32
        assert_eq!(u32::from_le_bytes(fat32.total_sectors), 1024000);
        assert_eq!(u32::from_le_bytes(fat32.sectors_per_fat), 504);
        assert_eq!(u32::from_le_bytes(fat32.root_cluster), 2);
        assert_eq!(u16::from_le_bytes(fat32.fsinfo_sector), 1);
        assert_eq!(u16::from_le_bytes(fat32.backup_boot_sector), 6);
    }

    /// # Test : Image trop petite
    /// 
    /// Vérifie que `initialize_fat32` retourne `None` si l'image fait moins de 63 bytes
    #[test]
    fn test_initialize_fat32_too_small() {
        let img = [0u8; 50]; // Seulement 50 bytes au lieu de 63
        
        let result = initialize_fat32(&img);
        assert!(result.is_none(), "Le parsing devrait échouer avec une image < 63 bytes");
    }

    /// # Test : Image vide
    /// 
    /// Vérifie que `initialize_fat32` retourne `None` avec une image vide
    #[test]
    fn test_initialize_fat32_empty() {
        let img = [];
        
        let result = initialize_fat32(&img);
        assert!(result.is_none(), "Le parsing devrait échouer avec une image vide");
    }

    /// # Test : Parsing d'une entrée de répertoire valide (fichier)
    /// 
    /// Ce test parse une entrée représentant un fichier "TEST.TXT" de 1024 bytes
    /// situé au cluster 5.
    #[test]
    fn test_parse_directory_entry_file() {
        let mut entry_data = [0u8; 32];
        
        // Nom au format 8.3 : "TEST    TXT"
        entry_data[0..11].copy_from_slice(b"TEST    TXT");
        
        // Attribut = 0x20 (fichier normal)
        entry_data[11] = 0x20;
        
        // NT Reserved = 0x00
        entry_data[12] = 0x00;
        
        // Creation time tenth = 0
        entry_data[13] = 0;
        
        // Dates/heures (on met des valeurs simples)
        entry_data[14..16].copy_from_slice(&0u16.to_le_bytes()); // creation_time
        entry_data[16..18].copy_from_slice(&0u16.to_le_bytes()); // creation_date
        entry_data[18..20].copy_from_slice(&0u16.to_le_bytes()); // last_access_date
        
        // First cluster high = 0 (bits 16-31 du cluster)
        entry_data[20..22].copy_from_slice(&0u16.to_le_bytes());
        
        // Modification time/date
        entry_data[22..24].copy_from_slice(&0u16.to_le_bytes());
        entry_data[24..26].copy_from_slice(&0u16.to_le_bytes());
        
        // First cluster low = 5 (bits 0-15 du cluster)
        entry_data[26..28].copy_from_slice(&5u16.to_le_bytes());
        
        // File size = 1024 bytes
        entry_data[28..32].copy_from_slice(&1024u32.to_le_bytes());
        
        // Parsing
        let result = parse_directory_entry(&entry_data);
        assert!(result.is_some(), "Le parsing devrait réussir avec une entrée valide");
        
        let entry = result.unwrap();
        
        // Vérifications
        assert_eq!(&entry.name, b"TEST    TXT");
        assert_eq!(entry.attributes, 0x20);
        assert_eq!(u16::from_le_bytes(entry.first_cluster_high), 0);
        assert_eq!(u16::from_le_bytes(entry.first_cluster_low), 5);
        assert_eq!(u32::from_le_bytes(entry.file_size), 1024);
        
        // Calcul du cluster complet (high << 16 | low)
        let cluster = (u16::from_le_bytes(entry.first_cluster_high) as u32) << 16
                    | (u16::from_le_bytes(entry.first_cluster_low) as u32);
        assert_eq!(cluster, 5);
    }

    /// # Test : Parsing d'une entrée de répertoire (dossier)
    /// 
    /// Ce test parse une entrée représentant un dossier "DOCS" au cluster 10.
    #[test]
    fn test_parse_directory_entry_directory() {
        let mut entry_data = [0u8; 32];
        
        // Nom : "DOCS       " (pas d'extension pour un dossier)
        entry_data[0..11].copy_from_slice(b"DOCS       ");
        
        // Attribut = 0x10 (répertoire)
        entry_data[11] = 0x10;
        
        // Cluster = 10
        entry_data[20..22].copy_from_slice(&0u16.to_le_bytes()); // high
        entry_data[26..28].copy_from_slice(&10u16.to_le_bytes()); // low
        
        // Taille = 0 (les dossiers ont toujours une taille de 0)
        entry_data[28..32].copy_from_slice(&0u32.to_le_bytes());
        
        let result = parse_directory_entry(&entry_data);
        assert!(result.is_some());
        
        let entry = result.unwrap();
        assert_eq!(entry.attributes, 0x10);
        assert_eq!(u16::from_le_bytes(entry.first_cluster_low), 10);
        assert_eq!(u32::from_le_bytes(entry.file_size), 0);
    }

    /// # Test : Parsing avec un gros cluster (> 65535)
    /// 
    /// Teste le cas où le numéro de cluster nécessite les bits hauts (cluster_high).
    /// Exemple : cluster 70000 nécessite first_cluster_high != 0
    #[test]
    fn test_parse_directory_entry_large_cluster() {
        let mut entry_data = [0u8; 32];
        
        // Nom quelconque
        entry_data[0..11].copy_from_slice(b"BIGFILE TXT");
        entry_data[11] = 0x20; // fichier
        
        // Cluster = 70000 = 0x00011170
        // High 16 bits = 0x0001
        // Low 16 bits = 0x1170
        let cluster_num: u32 = 70000;
        let cluster_high = ((cluster_num >> 16) & 0xFFFF) as u16;
        let cluster_low = (cluster_num & 0xFFFF) as u16;
        
        entry_data[20..22].copy_from_slice(&cluster_high.to_le_bytes());
        entry_data[26..28].copy_from_slice(&cluster_low.to_le_bytes());
        
        entry_data[28..32].copy_from_slice(&2048u32.to_le_bytes()); // taille
        
        let result = parse_directory_entry(&entry_data);
        assert!(result.is_some());
        
        let entry = result.unwrap();
        
        // Reconstruction du cluster
        let parsed_cluster = (u16::from_le_bytes(entry.first_cluster_high) as u32) << 16
                           | (u16::from_le_bytes(entry.first_cluster_low) as u32);
        assert_eq!(parsed_cluster, 70000);
    }

    /// # Test : Entrée de répertoire trop courte
    /// 
    /// Vérifie que `parse_directory_entry` retourne `None` si les données
    /// font moins de 32 bytes.
    #[test]
    fn test_parse_directory_entry_too_short() {
        let entry_data = [0u8; 20]; // Seulement 20 bytes au lieu de 32
        
        let result = parse_directory_entry(&entry_data);
        assert!(result.is_none(), "Le parsing devrait échouer avec < 32 bytes");
    }

    /// # Test : Entrée vide
    /// 
    /// Vérifie que `parse_directory_entry` retourne `None` avec des données vides
    #[test]
    fn test_parse_directory_entry_empty() {
        let entry_data = [];
        
        let result = parse_directory_entry(&entry_data);
        assert!(result.is_none(), "Le parsing devrait échouer avec des données vides");
    }

    /// # Test : Volume label (attribut 0x08)
    /// 
    /// Parse une entrée de type "volume label" (nom du disque).
    /// Ces entrées ont l'attribut 0x08 et sont généralement ignorées lors
    /// du listage des fichiers.
    #[test]
    fn test_parse_directory_entry_volume_label() {
        let mut entry_data = [0u8; 32];
        
        // Nom du volume : "MY DISK    "
        entry_data[0..11].copy_from_slice(b"MY DISK    ");
        
        // Attribut = 0x08 (volume label)
        entry_data[11] = 0x08;
        
        // Les autres champs sont à zéro pour un volume label
        
        let result = parse_directory_entry(&entry_data);
        assert!(result.is_some());
        
        let entry = result.unwrap();
        assert_eq!(entry.attributes, 0x08);
        assert_eq!(&entry.name, b"MY DISK    ");
    }
}
