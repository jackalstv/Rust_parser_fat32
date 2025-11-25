# 📚 Guide Complet du Système FAT32

---

## 🗺️ PARTIE 1 : VUE D'ENSEMBLE DU DISQUE

### Structure générale d'un disque FAT32

```
┌────────────────────────────────────────────────────────────┐
│  SECTEUR 0 : BOOT SECTOR (512 bytes)                      │
│  ├─ HeadBootSector (0-15 bytes)                           │
│  ├─ FAT16 Info (16-35 bytes) - Compatibilité             │
│  ├─ FAT32 Extended Info (36-89 bytes)                 # 📚 Guide Complet du Système FAT32---## 🗺️ PARTIE 1 : VUE D'ENSEMBLE DU DISQUE### Structure générale d'un disque FAT32```┌────────────────────────────────────────────────────────────┐│  SECTEUR 0 : BOOT SECTOR (512 bytes)                      ││  ├─ HeadBootSector (0-15 bytes)                           ││  ├─ FAT16 Info (16-35 bytes) - Compatibilité             ││  ├─ FAT32 Extended Info (36-89 bytes)                     ││  └─ Code de boot + Signature (90-511 bytes)               │├────────────────────────────────────────────────────────────┤│  SECTEURS 1-31 : SECTEURS RÉSERVÉS                        ││  (31 secteurs × 512 bytes = 15872 bytes)                  ││  ├─ Secteur 1 : FSInfo (informations sur l'espace libre) ││  ├─ Secteur 6 : Backup Boot Sector (copie du secteur 0)  ││  └─ Secteurs 2-5, 7-31 : Réservés/inutilisés             │├────────────────────────────────────────────────────────────┤│  SECTEURS 32-535 : FAT #1 (File Allocation Table)        ││  (504 secteurs × 512 bytes = 258048 bytes)                ││  Chaque entrée = 4 bytes = pointeur vers cluster suivant  ││  Nombre d'entrées = 258048 ÷ 4 = 64512 entrées           │├────────────────────────────────────────────────────────────┤│  SECTEURS 536-1039 : FAT #2 (Copie de sauvegarde)        ││  (504 secteurs × 512 bytes = 258048 bytes)                ││  Identique à FAT #1 pour la redondance                    │├────────────────────────────────────────────────────────────┤│  SECTEURS 1040+ : ZONE DE DONNÉES                         ││  (Divisée en clusters de 512 bytes chacun)                ││  ├─ Cluster 2 : Répertoire racine                        ││  ├─ Cluster 3+ : Fichiers et sous-répertoires            ││  └─ ...                                                    │└────────────────────────────────────────────────────────────┘```#### CALCULS- Position FAT #1 = 32 × 512 = 16384 bytes (0x4000)- Position FAT #2 = 536 × 512 = 274432 bytes (0x43000)- Position données = 1040 × 512 = 532480 bytes (0x82000)- Taille totale = 65536 × 512 = 33554432 bytes (32 MiB)---## 📋 PARTIE 2 : LE BOOT SECTOR (SECTEUR 0)### 2.1 - HeadBootSector (Bytes 0-15)| Offset | Taille | Nom Champ         | Valeur Hex        | Valeur Décodée | Description                                    ||--------|--------|-------------------|-------------------|----------------|------------------------------------------------|| 0-2    | 3 B    | jump              | EB 58 90          | JMP + NOP      | Instructions de saut vers le code de boot      || 3-10   | 8 B    | oem_name          | 6D 6B 66 73 2E 66 61 74 | "mkfs.fat"     | Nom du programme qui a formaté le disque       || 11-12  | 2 B    | bytes_per_sector  | 00 02             | 512            | Taille d'un secteur en bytes (little-endian)   || 13     | 1 B    | sectors_cluster   | 01                | 1              | Nombre de secteurs par cluster                 || 14-15  | 2 B    | reserved_sectors  | 20 00             | 32             | Nombre de secteurs réservés avant les FAT      || 16     | 1 B    | num_fats          | 02                | 2              | Nombre de tables FAT (toujours 2)              |#### Détails techniques- **jump** : `EB 58 90` = instruction x86 pour sauter vers le code de boot- **bytes_per_sector** : Toujours 512, 1024, 2048 ou 4096 (512 est le standard)- **sectors_cluster** : Peut être 1, 2, 4, 8, 16, 32, 64, 128- **reserved_sectors** : FAT12/16 = 1, FAT32 = généralement 32- **num_fats** : 2 pour la redondance (si FAT #1 corrompue, utiliser FAT #2)### 2.2 - FAT16 Info (Bytes 17-35) - Compatibilité uniquement| Offset | Taille | Nom Champ           | Valeur Hex | Valeur Décodée | Description                                    ||--------|--------|---------------------|------------|----------------|------------------------------------------------|| 17-18  | 2 B    | root_entries        | 00 00      | 0              | Nombre d'entrées dans le répertoire racine (FAT16 uniquement, 0 en FAT32) || 19-20  | 2 B    | total_sectors       | 00 00      | 0              | Nombre total de secteurs si < 65536 (0 en FAT32 car on utilise le champ 32-bit) || 21     | 1 B    | media_descriptor    | F8         | 0xF8           | Type de média (F8 = disque dur fixe)           || 22-23  | 2 B    | sectors_per_fat     | 00 00      | 0              | Secteurs par FAT pour FAT16 (0 en FAT32)       || 24-25  | 2 B    | sectors_per_track   | 20 00      | 32             | Secteurs par piste (géométrie CHS)             || 26-27  | 2 B    | num_heads           | 04 00      | 4              | Nombre de têtes de lecture (géométrie CHS)     || 28-31  | 4 B    | hidden_sectors      | 00 00 00 00| 0              | Nombre de secteurs cachés avant la partition   |#### Détails techniques- **media_descriptor** :   - `F0` = disquette 3.5"  - `F8` = disque dur  - `F9` = disquette 5.25" double face- **sectors_per_track & num_heads** : Obsolète avec les disques modernes (LBA), mais conservé pour compatibilité- **hidden_sectors** : Utilisé dans les partitions (offset de la partition sur le disque)### 2.3 - FAT32 Extended Info (Bytes 32-62)| Offset | Taille | Nom Champ             | Valeur Hex        | Valeur Décodée | Description                                    ||--------|--------|-----------------------|-------------------|----------------|------------------------------------------------|| 32-35  | 4 B    | total_sectors         | 00 00 01 00       | 65536          | Nombre total de secteurs (32-bit)              || 36-39  | 4 B    | sectors_per_fat       | F8 01 00 00       | 504            | Taille d'une table FAT en secteurs             || 40-41  | 2 B    | extended_flags        | 00 00             | 0              | Flags (bit 7 = FAT active, bits 0-3 = numéro FAT) || 42-43  | 2 B    | fs_version            | 00 00             | 0.0            | Version du système de fichiers (majeur.mineur) || 44-47  | 4 B    | root_cluster          | 02 00 00 00       | 2              | Numéro du cluster où commence le répertoire racine || 48-49  | 2 B    | fsinfo_sector         | 01 00             | 1              | Numéro du secteur FSInfo                       || 50-51  | 2 B    | backup_boot_sector    | 06 00             | 6              | Numéro du secteur de backup du boot sector     || 52-62  | 11 B   | reserve               | 00 00 ... 00      | 0...0          | Réservé (inutilisé)                            |#### Détails techniques- **total_sectors** : 65536 secteurs × 512 bytes = 33554432 bytes = 32 MiB- **sectors_per_fat** : 504 secteurs × 512 = 258048 bytes par table FAT- **extended_flags** :  - Bit 7 = 0 : Les 2 FAT sont mises à jour  - Bit 7 = 1 : Seule une FAT est active (bits 0-3 indiquent laquelle)- **root_cluster** : Toujours 2 normalement (les clusters 0 et 1 sont réservés)- **fsinfo_sector** : Secteur 1 contient des infos sur l'espace libre### 2.4 - Reste du Boot Sector (Bytes 63-511)| Offset  | Taille | Contenu                                        ||---------|--------|------------------------------------------------|| 63-89   | 27 B   | Extended Boot Record (numéro de volume, label, type FS) || 90-509  | 420 B  | Code de boot (instructions x86 pour charger l'OS) || 510-511 | 2 B    | Signature de boot (55 AA) - Indique un secteur bootable |---## 🗂️ PARTIE 3 : LA TABLE FAT (File Allocation Table)### 3.1 - Principe de fonctionnementLa FAT est une **table de pointeurs** qui indique où se trouvent les morceaux (clusters) d'un fichier.```Exemple : Fichier "PHOTO.JPG" de 1536 bytes (3 clusters de 512 bytes)FAT Table :┌─────────┬──────────┬─────────────────────────────────┐│ Index   │ Valeur   │ Signification                   │├─────────┼──────────┼─────────────────────────────────┤│ 0       │ 0FFFFFF8 │ Réservé (type de média)         ││ 1       │ 0FFFFFFF │ Réservé (fin de chaîne)         ││ 2       │ 0FFFFFFF │ Répertoire racine (fin)         ││ 3       │ 00000005 │ PHOTO.JPG commence ici → va au 5││ 4       │ 00000000 │ Cluster libre (vide)            ││ 5       │ 00000007 │ Suite de PHOTO.JPG → va au 7    ││ 6       │ 00000000 │ Cluster libre                   ││ 7       │ 0FFFFFFF │ Fin de PHOTO.JPG (EOF)          ││ ...     │ ...      │ ...                             │└─────────┴──────────┴─────────────────────────────────┘Donc PHOTO.JPG utilise : cluster 3 → 5 → 7 (fin)```### 3.2 - Format d'une entrée FAT32Chaque entrée = **4 bytes (32 bits)**```┌─────────┬─────────┬─────────┬─────────┐│ Byte 3  │ Byte 2  │ Byte 1  │ Byte 0  ││ (MSB)   │         │         │ (LSB)   │└─────────┴─────────┴─────────┴─────────┘    ↑                               ↑    └─ Bits 28-31 : Réservés        └─ Bits 0-27 : Numéro de clusterIMPORTANT : Seuls les 28 bits de poids faible sont utilisés !Masque à appliquer : valeur & 0x0FFFFFFF```### 3.3 - Valeurs spéciales dans la FAT| Valeur (Hex)      | Signification                                    ||-------------------|--------------------------------------------------|| 0x00000000        | Cluster libre (disponible)                       || 0x00000001        | Réservé (invalide)                               || 0x00000002-0x0FFFFFEF | Numéro du cluster suivant dans la chaîne     || 0x0FFFFFF0-0x0FFFFFF6 | Réservé                                      || 0x0FFFFFF7        | Cluster défectueux (bad sector)                  || 0x0FFFFFF8-0x0FFFFFFF | Fin de fichier (EOF - End Of File)           |### 3.4 - Calculs pour lire la FAT```Position d'une entrée FAT pour le cluster N :fat_entry_offset = fat_start + (N × 4)Où :- fat_start = reserved_sectors × bytes_per_sector- N = numéro du cluster (≥ 2)- × 4 car chaque entrée = 4 bytesExemple pour votre disque (cluster 5) :fat_entry_offset = 16384 + (5 × 4) = 16384 + 20 = 16404 bytes```### 3.5 - Algorithme pour lire un fichier complet```1. Trouver le premier cluster du fichier (depuis l'entrée de répertoire)2. cluster_actuel = premier_cluster3. RÉPÉTER :   a. Lire les données du cluster_actuel   b. Aller lire l'entrée FAT[cluster_actuel]   c. valeur = FAT[cluster_actuel] & 0x0FFFFFFF      d. SI valeur ≥ 0x0FFFFFF8 :         → FIN (c'était le dernier cluster)      SINON :         → cluster_actuel = valeur         → Retour en 3.a```---## 📁 PARTIE 4 : LE RÉPERTOIRE RACINE (CLUSTER 2)### 4.1 - Position et taille```Position du cluster 2 :cluster_offset = data_offset + ((2 - 2) × sectors_per_cluster × bytes_per_sector)               = 532480 + (0 × 1 × 512)               = 532480 bytesTaille du cluster :cluster_size = 1 × 512 = 512 bytesDonc le répertoire racine = bytes 532480 à 532991 de l'image```### 4.2 - Structure d'une entrée de répertoire (32 bytes)| Offset | Taille | Nom Champ             | Type    | Description                                    ||--------|--------|-----------------------|---------|------------------------------------------------|| 0-10   | 11 B   | name                  | char[11]| Nom au format 8.3 (8 chars + 3 ext)            || 11     | 1 B    | attributes            | u8      | Attributs du fichier (voir tableau ci-dessous) || 12     | 1 B    | reserved              | u8      | Réservé pour Windows NT                        || 13     | 1 B    | creation_time_tenth   | u8      | Dixièmes de seconde de création (0-199)        || 14-15  | 2 B    | creation_time         | u16     | Heure de création (format DOS)                 || 16-17  | 2 B    | creation_date         | u16     | Date de création (format DOS)                  || 18-19  | 2 B    | last_access_date      | u16     | Date du dernier accès                          || 20-21  | 2 B    | first_cluster_high    | u16     | 16 bits de poids fort du cluster               || 22-23  | 2 B    | last_write_time       | u16     | Heure de dernière modification                 || 24-25  | 2 B    | last_write_date       | u16     | Date de dernière modification                  || 26-27  | 2 B    | first_cluster_low     | u16     | 16 bits de poids faible du cluster             || 28-31  | 4 B    | file_size             | u32     | Taille du fichier en bytes                     |### 4.3 - Attributs (Byte 11)| Bit | Valeur | Nom         | Description                                    ||-----|--------|-------------|------------------------------------------------|| 0   | 0x01   | READ_ONLY   | Fichier en lecture seule                       || 1   | 0x02   | HIDDEN      | Fichier caché                                  || 2   | 0x04   | SYSTEM      | Fichier système                                || 3   | 0x08   | VOLUME_LABEL| Label du volume (nom du disque)                || 4   | 0x10   | DIRECTORY   | C'est un répertoire (dossier)                  || 5   | 0x20   | ARCHIVE     | Fichier d'archive (fichier normal modifié)     || 6-7 | 0x40-0x80 | Inutilisé | Réservés                                       |#### Combinaisons spéciales- `0x0F` (tous les bits 0-3) = Entrée LFN (Long File Name - noms longs)- `0x08` = Volume label uniquement- `0x10` = Répertoire- `0x20` = Fichier normal#### Comment tester en Rust```rustif attributes & 0x10 != 0 {    // C'est un répertoire}if attributes & 0x08 != 0 {    // C'est le label du volume}```### 4.4 - Format du nom (Bytes 0-10)Le nom utilise le format **8.3** :- 8 caractères pour le nom- 3 caractères pour l'extension- Pas de point '.' dans le tableau- Rempli avec des espaces (0x20)```Exemples :Nom réel         | Stockage dans l'entrée (11 bytes)-----------------+----------------------------------"README.TXT"     | [52 45 41 44 4D 45 20 20 20 54 58 54]                 |  R  E  A  D  M  E  _  _  _  T  X  T                 "PHOTO.JPG"      | [50 48 4F 54 4F 20 20 20 20 4A 50 47]                 |  P  H  O  T  O  _  _  _  _  J  P  G                 "AUTOEXEC.BAT"   | [41 55 54 4F 45 58 45 43 20 42 41 54]                 |  A  U  T  O  E  X  E  C  _  B  A  T                 "A"              | [41 20 20 20 20 20 20 20 20 20 20 20]                 |  A  _  _  _  _  _  _  _  _  _  _  _"DOSSIER"        | [44 4F 53 53 49 45 52 20 20 20 20 20](répertoire)     |  D  O  S  S  I  E  R  _  _  _  _  _```### 4.5 - Valeurs spéciales du premier byte (Byte 0)| Valeur | Signification                                    ||--------|--------------------------------------------------|| 0x00   | Cette entrée et toutes les suivantes sont vides (fin du répertoire) || 0x05   | Le premier caractère est vraiment 0xE5 (Kanji)  || 0xE5   | Entrée supprimée (fichier effacé)               || 0x2E   | Entrée "." (répertoire actuel) ou ".." (parent) |### 4.6 - Reconstruction du numéro de clusterLe numéro de cluster est stocké en **2 parties de 16 bits** :```first_cluster_high (bytes 20-21) : 16 bits de poids fortfirst_cluster_low  (bytes 26-27) : 16 bits de poids faibleExemple :first_cluster_high = 0x0000 (bytes : 00 00)first_cluster_low  = 0x0005 (bytes : 05 00)Calcul :cluster_high = u16::from_le_bytes([00, 00]) = 0cluster_low  = u16::from_le_bytes([05, 00]) = 5first_cluster = (cluster_high << 16) | cluster_low              = (0 << 16) | 5              = 0x00000000 | 0x00000005              = 0x00000005              = 5Le fichier commence au cluster 5 !```**Pourquoi en 2 parties ?**- Compatibilité avec FAT16 qui n'utilisait que 16 bits- FAT32 a ajouté les 16 bits supplémentaires (high) plus tard### 4.7 - Format des dates et heures DOS#### Format de l'heure (16 bits)```Bits 15-11 : Heures (0-23)Bits 10-5  : Minutes (0-59)Bits 4-0   : Secondes / 2 (0-29, donc 0-58 secondes)Exemple : 0x8C65 = 1000 1100 0110 0101Heures   = 10001 = 17Minutes  = 100011 = 35Secondes = 00101 × 2 = 10→ 17:35:10```#### Format de la date (16 bits)```Bits 15-9 : Année depuis 1980 (0-127, donc 1980-2107)Bits 8-5  : Mois (1-12)Bits 4-0  : Jour (1-31)Exemple : 0x5B6D = 0101 1011 0110 1101Année  = 0101101 = 45 → 1980 + 45 = 2025Mois   = 1011 = 11 (novembre)Jour   = 01101 = 13→ 13/11/2025```---## 🔍 PARTIE 5 : EXEMPLE CONCRET DE LECTURE### 5.1 - Votre exemple : "MYDISK" (Label du volume)```Bytes bruts du cluster racine (premiers 32 bytes) :[4D, 59, 44, 49, 53, 4B, 20, 20, 20, 20, 20, 08, 00, 00,  CF, 7B, 6D, 5B, 6D, 5B, 00, 00, CF, 7B, 6D, 5B, 00, 00,  00, 00, 00, 00]```#### Décodage| Offset | Bytes          | Champ                 | Valeur Décodée     ||--------|----------------|-----------------------|--------------------|| 0-10   | 4D 59 44 49 53 4B 20 20 20 20 20 | name | "MYDISK     " || 11     | 08             | attributes            | 0x08 = Volume Label|| 12     | 00             | reserved              | 0                  || 13     | 00             | creation_time_tenth   | 0                  || 14-15  | CF 7B          | creation_time         | 0x7BCF             || 16-17  | 6D 5B          | creation_date         | 0x5B6D             || 18-19  | 6D 5B          | last_access_date      | 0x5B6D             || 20-21  | 00 00          | first_cluster_high    | 0                  || 22-23  | CF 7B          | last_write_time       | 0x7BCF             || 24-25  | 6D 5B          | last_write_date       | 0x5B6D             || 26-27  | 00 00          | first_cluster_low     | 0                  || 28-31  | 00 00 00 00    | file_size             | 0                  |#### Interprétation- **Nom** : "MYDISK" (label du disque, pas un fichier)- **Attributs** : 0x08 = Volume Label → À ignorer dans la liste des fichiers- **Date de création** : 13/11/2025- **Heure de création** : 15:30:31 (environ)- **Pas de cluster** : Le label n'a pas de données associées- **Taille** : 0 bytes### 5.2 - Exemple d'un vrai fichier```Supposons la deuxième entrée (bytes 32-63) :[52, 45, 41, 44, 4D, 45, 20, 20, 20, 54, 58, 54, 20, 00,  00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00,  03, 00, 00, 00, 00, 02, 00, 00]```#### Décodage| Offset | Bytes          | Champ                 | Valeur Décodée     ||--------|----------------|-----------------------|--------------------|| 0-10   | 52 45 41 44 4D 45 20 20 20 54 58 54 | name | "README  TXT" → "README.TXT" || 11     | 20             | attributes            | 0x20 = Archive (fichier normal) || 20-21  | 00 00          | first_cluster_high    | 0                  || 26-27  | 03 00          | first_cluster_low     | 3                  || 28-31  | 00 02 00 00    | file_size             | 512 bytes          |#### Interprétation- **Nom** : "README.TXT"- **Type** : Fichier normal (0x20)- **Premier cluster** : 3- **Taille** : 512 bytes (exactement 1 cluster)#### Pour lire ce fichier1. Aller au cluster 3 : offset = 532480 + ((3-2) × 512) = 5329922. Lire 512 bytes depuis l'offset 5329923. Vérifier la FAT[3] : si EOF (≥ 0x0FFFFFF8), c'est fini, sinon continuer---## 🧮 PARTIE 6 : TOUTES LES FORMULES DE CALCUL### 6.1 - Formules de base```1. Taille d'un secteur :   bytes_per_sector = u16::from_le_bytes(header.bytes_per_sector)2. Taille d'un cluster :   cluster_size = sectors_per_cluster × bytes_per_sector3. Nombre de clusters de données :   data_sectors = total_sectors - reserved_sectors - (num_fats × sectors_per_fat)   total_clusters = data_sectors / sectors_per_cluster4. Taille totale du disque :   disk_size = total_sectors × bytes_per_sector```### 6.2 - Formules de position```5. Position du début de la FAT #1 :   fat_offset = reserved_sectors × bytes_per_sector6. Position du début de la FAT #2 :   fat2_offset = fat_offset + (sectors_per_fat × bytes_per_sector)7. Position du début de la zone de données :   data_offset = reserved_sectors × bytes_per_sector                + (num_fats × sectors_per_fat × bytes_per_sector)      OU (équivalent) :   data_offset = (reserved_sectors + num_fats × sectors_per_fat) × bytes_per_sector8. Position d'un cluster N :   cluster_offset = data_offset + ((N - 2) × sectors_per_cluster × bytes_per_sector)      Note : -2 car les clusters commencent à 2 (0 et 1 sont réservés)9. Position d'une entrée FAT :   fat_entry_offset = fat_offset + (cluster_number × 4)```### 6.3 - Formules pour les fichiers```10. Nombre de clusters nécessaires pour un fichier :    clusters_needed = (file_size + cluster_size - 1) / cluster_size        Exemple : fichier de 1000 bytes, clusters de 512 bytes    clusters_needed = (1000 + 512 - 1) / 512 = 1511 / 512 = 2.95... = 3 clusters11. Espace gaspillé (slack space) :    slack = (clusters_needed × cluster_size) - file_size        Exemple : 3 clusters de 512 = 1536 bytes pour un fichier de 1000 bytes    slack = 1536 - 1000 = 536 bytes perdus12. Espace libre sur le disque :    free_clusters = nombre de valeurs 0x00000000 dans la FAT    free_space = free_clusters × cluster_size```---## 📊 PARTIE 7 : TABLEAU RÉCAPITULATIF DE VOTRE DISQUE### 7.1 - Caractéristiques générales| Propriété                | Valeur        | Calcul/Notes                           ||--------------------------|---------------|----------------------------------------|| Type de système          | FAT32         | Version 0.0                            || Label du volume          | MYDISK        | Stocké dans le répertoire racine       || Taille totale            | 33554432 B    | 65536 secteurs × 512 bytes = 32 MiB    || Taille d'un secteur      | 512 B         | Standard                               || Secteurs par cluster     | 1             | cluster_size = 512 bytes               || Secteurs réservés        | 32            | 16384 bytes avant la FAT               || Nombre de FAT            | 2             | Redondance                             || Secteurs par FAT         | 504           | 258048 bytes par FAT                   || Cluster du répertoire racine | 2         | Standard FAT32                         || Secteur FSInfo           | 1             | Infos sur l'espace libre               || Backup boot sector       | 6             | Copie du secteur 0                     |### 7.2 - Carte mémoire du disque| Zone                     | Début (bytes) | Fin (bytes) | Taille (bytes) | Taille (KiB) ||--------------------------|---------------|-------------|----------------|--------------|| Boot Sector              | 0             | 511         | 512            | 0.5          || Secteurs réservés        | 512           | 16383       | 15872          | 15.5         || FAT #1                   | 16384         | 274431      | 258048         | 252          || FAT #2                   | 274432        | 532479      | 258048         | 252          || Zone de données          | 532480        | 33554431    | 33021952       | 32256        || **TOTAL**                | **0**         | **33554431**| **33554432**   | **32768**    |### 7.3 - Statistiques des clusters| Statistique              | Valeur        | Calcul                                 ||--------------------------|---------------|----------------------------------------|| Total de clusters        | 64512         | (65536-32-1008) / 1 = 64496            || Premier cluster de données | 2           | Toujours 2 en FAT32                    || Dernier cluster          | 64513         | 2 + 64512 - 1                          || Clusters réservés FAT    | 2             | Clusters 0 et 1                        || Entrées par FAT          | 64512         | 258048 / 4                             |---## 🎓 PARTIE 8 : ALGORITHMES DÉTAILLÉS### 8.1 - Algorithme : Lire une entrée FAT```FONCTION read_fat_entry(img, head, cluster_num):    DÉBUT        // Calculer la position de l'entrée        fat_offset ← reserved_sectors × bytes_per_sector        entry_offset ← fat_offset + (cluster_num × 4)                // Lire 4 bytes en little-endian        byte0 ← img[entry_offset]        byte1 ← img[entry_offset + 1]        byte2 ← img[entry_offset + 2]        byte3 ← img[entry_offset + 3]                // Reconstruire le u32        value ← byte0 | (byte1 << 8) | (byte2 << 16) | (byte3 << 24)                // Masquer les 4 bits de poids fort        value ← value & 0x0FFFFFFF                RETOURNER value    FIN```### 8.2 - Algorithme : Lire un fichier complet```FONCTION read_file(img, head, fat32, first_cluster, file_size):    DÉBUT        buffer ← tableau vide        cluster_actuel ← first_cluster        bytes_lus ← 0                TANT QUE bytes_lus < file_size FAIRE            // Calculer position du cluster            cluster_offset ← calculate_cluster_offset(head, fat32, cluster_actuel)            cluster_size ← calculate_cluster_size(head)                        // Combien de bytes lire dans ce cluster ?            bytes_restants ← file_size - bytes_lus            bytes_a_lire ← MIN(cluster_size, bytes_restants)                        // Lire les données            données ← img[cluster_offset .. cluster_offset + bytes_a_lire]            buffer.append(données)            bytes_lus ← bytes_lus + bytes_a_lire                        // Trouver le cluster suivant via la FAT            fat_entry ← read_fat_entry(img, head, cluster_actuel)                        SI fat_entry ≥ 0x0FFFFFF8 ALORS                // Fin de fichier                SORTIR DE LA BOUCLE            SINON                cluster_actuel ← fat_entry            FIN SI        FIN TANT QUE                RETOURNER buffer    FIN```### 8.3 - Algorithme : Lister un répertoire```FONCTION list_directory(img, head, fat32, dir_cluster):    DÉBUT        fichiers ← liste vide        cluster_actuel ← dir_cluster                RÉPÉTER            // Lire le cluster du répertoire            cluster_offset ← calculate_cluster_offset(head, fat32, cluster_actuel)            cluster_size ← calculate_cluster_size(head)            cluster_data ← img[cluster_offset .. cluster_offset + cluster_size]                        // Parcourir par blocs de 32 bytes            POUR i DE 0 À cluster_size PAR PAS DE 32 FAIRE                entry_data ← cluster_data[i .. i+32]                                // Vérifier le premier byte                SI entry_data[0] = 0x00 ALORS                    // Plus d'entrées                    RETOURNER fichiers                FIN SI                                SI entry_data[0] = 0xE5 ALORS                    // Entrée supprimée, passer à la suivante                    CONTINUER                FIN SI                                SI entry_data[0] = 0x2E ALORS                    // Entrée . ou .., ignorer                    CONTINUER                FIN SI                                // Parser l'entrée                entry ← parse_directory_entry(entry_data)                                // Ignorer le label du volume                SI entry.attributes = 0x08 ALORS                    CONTINUER                FIN SI                                // Ajouter à la liste                fichiers.append(entry)            FIN POUR                        // Vérifier s'il y a un cluster suivant            fat_entry ← read_fat_entry(img, head, cluster_actuel)                        SI fat_entry ≥ 0x0FFFFFF8 ALORS                // Fin du répertoire                SORTIR            SINON                cluster_actuel ← fat_entry            FIN SI        JUSQU'À FAUX                RETOURNER fichiers    FIN```### 8.4 - Algorithme : Parser une entrée de répertoire```FONCTION parse_directory_entry(data):    DÉBUT        entry ← nouvelle DirectoryEntry                // Nom (11 bytes)        entry.name ← data[0..11]                // Attributs (1 byte)        entry.attributes ← data[11]                // Cluster (2 parties de 2 bytes)        cluster_high ← data[20] | (data[21] << 8)        cluster_low  ← data[26] | (data[27] << 8)        entry.first_cluster ← (cluster_high << 16) | cluster_low                // Taille (4 bytes)        entry.file_size ← data[28] | (data[29] << 8) |                           (data[30] << 16) | (data[31] << 24)                RETOURNER entry    FIN```---## 🔧 PARTIE 9 : CONSEILS DE DÉBOGAGE### 9.1 - Vérifications à faire```✅ Checklist de validation :1. Boot Sector :   □ Signature de boot = 0x55AA aux bytes 510-511   □ bytes_per_sector = 512 (ou 1024, 2048, 4096)   □ sectors_per_cluster = puissance de 2 (1, 2, 4, 8, ...)   □ num_fats = 2   □ root_cluster = 22. Calculs :   □ fat_offset = reserved_sectors × 512   □ data_offset > fat_offset + (2 × sectors_per_fat × 512)   □ cluster_offset pour cluster 2 = data_offset3. Répertoire :   □ Première entrée peut être un volume label (attr = 0x08)   □ Entrées se terminent par byte 0x00   □ Les noms sont en majuscules ASCII4. FAT :   □ FAT[0] = 0x0FFFFFF8 (type de média)   □ FAT[1] = 0x0FFFFFFF (EOF)   □ FAT[2] = généralement EOF (répertoire racine = 1 cluster)```### 9.2 - Affichages de débogage utiles```rust// Afficher une entrée de répertoire complèteprintln!("Entrée {} :", index);println!("  Bytes bruts : {:02X?}", entry_data);println!("  Nom : {:?}", String::from_utf8_lossy(&entry.name));println!("  Attributs : 0x{:02X}", entry.attributes);println!("  Cluster : {}", first_cluster);println!("  Taille : {} bytes", file_size);// Afficher une portion de la FATfor i in 0..10 {    let value = read_fat_entry(img, head, i);    println!("FAT[{}] = 0x{:08X}", i, value);}// Afficher les premiers bytes d'un clusterlet cluster_data = read_cluster(img, head, fat32, cluster_num);println!("Cluster {} : {:02X?}", cluster_num, &cluster_data[0..64]);```---## 📚 PARTIE 10 : GLOSSAIRE| Terme            | Définition                                                           ||------------------|----------------------------------------------------------------------|| **Secteur**      | Plus petite unité adressable sur un disque (512 bytes standard)     || **Cluster**      | Groupe de secteurs, unité d'allocation (1 secteur = 512 bytes ici)  || **FAT**          | File Allocation Table - table qui indique où sont les fichiers      || **Boot Sector**  | Premier secteur contenant les infos du système de fichiers          || **EOF**          | End Of File - marque la fin d'un fichier dans la FAT                || **Little Endian**| Format où le byte de poids faible est en premier (Intel/x86)        || **Big Endian**   | Format où le byte de poids fort est en premier (Motorola)           || **Slack Space**  | Espace gaspillé dans le dernier cluster d'un fichier                || **Volume Label** | Nom du disque (ex: "MYDISK")                                         || **8.3 Format**   | Format de nom: 8 chars + 3 d'extension (ex: "README.TXT")           || **LFN**          | Long File Name - support des noms longs (> 8.3)                     || **CHS**          | Cylinder-Head-Sector - ancienne méthode d'adressage disque          || **LBA**          | Logical Block Addressing - méthode moderne d'adressage               || **FSInfo**       | Secteur contenant des infos sur l'espace libre                      |---## 📖 PARTIE 11 : EXEMPLES DE CODE RUST### 11.1 - Structures de base```rustpub struct HeadBootSector {    pub jump: [u8; 3],    pub oem_name: [u8; 8],    pub bytes_per_sector: [u8; 2],    pub sectors_cluster: [u8; 1],    pub reserved_sectors: [u8; 2],    pub num_fats: [u8; 1],}pub struct FAT32 {    pub total_sectors: [u8; 4],    pub sectors_per_fat: [u8; 4],    pub extended_flags: [u8; 2],    pub fs_version: [u8; 2],    pub root_cluster: [u8; 4],    pub fsinfo_sector: [u8; 2],    pub backup_boot_sector: [u8; 2],    pub reserve: [u8; 11],}pub struct DirectoryEntry {    pub name: [u8; 11],    pub attributes: u8,    pub first_cluster_high: [u8; 2],    pub first_cluster_low: [u8; 2],    pub file_size: [u8; 4],}```### 11.2 - Fonction de calcul de position```rustpub fn calculate_cluster_offset(head: &HeadBootSector, fat32: &FAT32, cluster_num: u32) -> u32 {    let reserved_sectors = u16::from_le_bytes(head.reserved_sectors) as u32;    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u32;    let num_fats = head.num_fats[0] as u32;    let sectors_per_fat = u32::from_le_bytes(fat32.sectors_per_fat);    let sectors_per_cluster = head.sectors_cluster[0] as u32;        let data_offset = reserved_sectors * bytes_per_sector                     + (num_fats * sectors_per_fat * bytes_per_sector);        data_offset + ((cluster_num - 2) * sectors_per_cluster * bytes_per_sector)}```### 11.3 - Fonction de parsing d'entrée```rustpub fn parse_directory_entry(data: &[u8]) -> DirectoryEntry {    DirectoryEntry {        name: data[0..11].try_into().unwrap(),        attributes: data[11],        first_cluster_high: data[20..22].try_into().unwrap(),        first_cluster_low: data[26..28].try_into().unwrap(),        file_size: data[28..32].try_into().unwrap(),    }}```### 11.4 - Boucle de lecture du répertoire```rust// Lire le cluster racinelet root_cluster = u32::from_le_bytes(fat32.root_cluster);let cluster_offset = calculate_cluster_offset(&head, &fat32, root_cluster) as usize;let cluster_size = calculate_cluster_size(&head) as usize;let root_data = &img[cluster_offset..cluster_offset + cluster_size];// Parcourir les entréesfor i in (0..root_data.len()).step_by(32) {    if i + 32 > root_data.len() {        break;    }        let entry_data = &root_data[i..i+32];        // Vérifications    if entry_data[0] == 0x00 { break; }    if entry_data[0] == 0xE5 { continue; }    if entry_data[0] == 0x2E { continue; }        // Parser    let entry = parse_directory_entry(entry_data);        // Ignorer volume label    if entry.attributes == 0x08 {        continue;    }        // Reconstruire le cluster    let cluster_high = u16::from_le_bytes(entry.first_cluster_high) as u32;    let cluster_low = u16::from_le_bytes(entry.first_cluster_low) as u32;    let first_cluster = (cluster_high << 16) | cluster_low;        // Taille    let file_size = u32::from_le_bytes(entry.file_size);        // Nom    let name = String::from_utf8_lossy(&entry.name);        // Type    let file_type = if entry.attributes & 0x10 != 0 {        "📁 DOSSIER"    } else {        "📄 FICHIER"    };        println!("{} : {} (cluster: {}, taille: {} bytes)",              file_type, name.trim(), first_cluster, file_size);}```---**Fin du guide complet FAT32** 🎉Ce document contient toutes les informations nécessaires pour comprendre et implémenter un parser FAT32 en Rust     │
│  └─ Code de boot + Signature (90-511 bytes)               │
├────────────────────────────────────────────────────────────┤
│  SECTEURS 1-31 : SECTEURS RÉSERVÉS                        │
│  (31 secteurs × 512 bytes = 15872 bytes)                  │
│  ├─ Secteur 1 : FSInfo (informations sur l'espace libre) │
│  ├─ Secteur 6 : Backup Boot Sector (copie du secteur 0)  │
│  └─ Secteurs 2-5, 7-31 : Réservés/inutilisés             │
├────────────────────────────────────────────────────────────┤
│  SECTEURS 32-535 : FAT #1 (File Allocation Table)        │
│  (504 secteurs × 512 bytes = 258048 bytes)                │
│  Chaque entrée = 4 bytes = pointeur vers cluster suivant  │
│  Nombre d'entrées = 258048 ÷ 4 = 64512 entrées           │
├────────────────────────────────────────────────────────────┤
│  SECTEURS 536-1039 : FAT #2 (Copie de sauvegarde)        │
│  (504 secteurs × 512 bytes = 258048 bytes)                │
│  Identique à FAT #1 pour la redondance                    │
├────────────────────────────────────────────────────────────┤
│  SECTEURS 1040+ : ZONE DE DONNÉES                         │
│  (Divisée en clusters de 512 bytes chacun)                │
│  ├─ Cluster 2 : Répertoire racine                        │
│  ├─ Cluster 3+ : Fichiers et sous-répertoires            │
│  └─ ...                                                    │
└────────────────────────────────────────────────────────────┘
```

#### CALCULS
- Position FAT #1 = 32 × 512 = 16384 bytes (0x4000)
- Position FAT #2 = 536 × 512 = 274432 bytes (0x43000)
- Position données = 1040 × 512 = 532480 bytes (0x82000)
- Taille totale = 65536 × 512 = 33554432 bytes (32 MiB)

---

## 📋 PARTIE 2 : LE BOOT SECTOR (SECTEUR 0)

### 2.1 - HeadBootSector (Bytes 0-15)

| Offset | Taille | Nom Champ         | Valeur Hex        | Valeur Décodée | Description                                    |
|--------|--------|-------------------|-------------------|----------------|------------------------------------------------|
| 0-2    | 3 B    | jump              | EB 58 90          | JMP + NOP      | Instructions de saut vers le code de boot      |
| 3-10   | 8 B    | oem_name          | 6D 6B 66 73 2E 66 61 74 | "mkfs.fat"     | Nom du programme qui a formaté le disque       |
| 11-12  | 2 B    | bytes_per_sector  | 00 02             | 512            | Taille d'un secteur en bytes (little-endian)   |
| 13     | 1 B    | sectors_cluster   | 01                | 1              | Nombre de secteurs par cluster                 |
| 14-15  | 2 B    | reserved_sectors  | 20 00             | 32             | Nombre de secteurs réservés avant les FAT      |
| 16     | 1 B    | num_fats          | 02                | 2              | Nombre de tables FAT (toujours 2)              |

#### Détails techniques
- **jump** : `EB 58 90` = instruction x86 pour sauter vers le code de boot
- **bytes_per_sector** : Toujours 512, 1024, 2048 ou 4096 (512 est le standard)
- **sectors_cluster** : Peut être 1, 2, 4, 8, 16, 32, 64, 128
- **reserved_sectors** : FAT12/16 = 1, FAT32 = généralement 32
- **num_fats** : 2 pour la redondance (si FAT #1 corrompue, utiliser FAT #2)

### 2.2 - FAT16 Info (Bytes 17-35) - Compatibilité uniquement

| Offset | Taille | Nom Champ           | Valeur Hex | Valeur Décodée | Description                                    |
|--------|--------|---------------------|------------|----------------|------------------------------------------------|
| 17-18  | 2 B    | root_entries        | 00 00      | 0              | Nombre d'entrées dans le répertoire racine (FAT16 uniquement, 0 en FAT32) |
| 19-20  | 2 B    | total_sectors       | 00 00      | 0              | Nombre total de secteurs si < 65536 (0 en FAT32 car on utilise le champ 32-bit) |
| 21     | 1 B    | media_descriptor    | F8         | 0xF8           | Type de média (F8 = disque dur fixe)           |
| 22-23  | 2 B    | sectors_per_fat     | 00 00      | 0              | Secteurs par FAT pour FAT16 (0 en FAT32)       |
| 24-25  | 2 B    | sectors_per_track   | 20 00      | 32             | Secteurs par piste (géométrie CHS)             |
| 26-27  | 2 B    | num_heads           | 04 00      | 4              | Nombre de têtes de lecture (géométrie CHS)     |
| 28-31  | 4 B    | hidden_sectors      | 00 00 00 00| 0              | Nombre de secteurs cachés avant la partition   |

#### Détails techniques
- **media_descriptor** : 
  - `F0` = disquette 3.5"
  - `F8` = disque dur
  - `F9` = disquette 5.25" double face
- **sectors_per_track & num_heads** : Obsolète avec les disques modernes (LBA), mais conservé pour compatibilité
- **hidden_sectors** : Utilisé dans les partitions (offset de la partition sur le disque)

### 2.3 - FAT32 Extended Info (Bytes 32-62)

| Offset | Taille | Nom Champ             | Valeur Hex        | Valeur Décodée | Description                                    |
|--------|--------|-----------------------|-------------------|----------------|------------------------------------------------|
| 32-35  | 4 B    | total_sectors         | 00 00 01 00       | 65536          | Nombre total de secteurs (32-bit)              |
| 36-39  | 4 B    | sectors_per_fat       | F8 01 00 00       | 504            | Taille d'une table FAT en secteurs             |
| 40-41  | 2 B    | extended_flags        | 00 00             | 0              | Flags (bit 7 = FAT active, bits 0-3 = numéro FAT) |
| 42-43  | 2 B    | fs_version            | 00 00             | 0.0            | Version du système de fichiers (majeur.mineur) |
| 44-47  | 4 B    | root_cluster          | 02 00 00 00       | 2              | Numéro du cluster où commence le répertoire racine |
| 48-49  | 2 B    | fsinfo_sector         | 01 00             | 1              | Numéro du secteur FSInfo                       |
| 50-51  | 2 B    | backup_boot_sector    | 06 00             | 6              | Numéro du secteur de backup du boot sector     |
| 52-62  | 11 B   | reserve               | 00 00 ... 00      | 0...0          | Réservé (inutilisé)                            |

#### Détails techniques
- **total_sectors** : 65536 secteurs × 512 bytes = 33554432 bytes = 32 MiB
- **sectors_per_fat** : 504 secteurs × 512 = 258048 bytes par table FAT
- **extended_flags** :
  - Bit 7 = 0 : Les 2 FAT sont mises à jour
  - Bit 7 = 1 : Seule une FAT est active (bits 0-3 indiquent laquelle)
- **root_cluster** : Toujours 2 normalement (les clusters 0 et 1 sont réservés)
- **fsinfo_sector** : Secteur 1 contient des infos sur l'espace libre

### 2.4 - Reste du Boot Sector (Bytes 63-511)

| Offset  | Taille | Contenu                                        |
|---------|--------|------------------------------------------------|
| 63-89   | 27 B   | Extended Boot Record (numéro de volume, label, type FS) |
| 90-509  | 420 B  | Code de boot (instructions x86 pour charger l'OS) |
| 510-511 | 2 B    | Signature de boot (55 AA) - Indique un secteur bootable |

---

## 🗂️ PARTIE 3 : LA TABLE FAT (File Allocation Table)

### 3.1 - Principe de fonctionnement

La FAT est une **table de pointeurs** qui indique où se trouvent les morceaux (clusters) d'un fichier.

```
Exemple : Fichier "PHOTO.JPG" de 1536 bytes (3 clusters de 512 bytes)

FAT Table :
┌─────────┬──────────┬─────────────────────────────────┐
│ Index   │ Valeur   │ Signification                   │
├─────────┼──────────┼─────────────────────────────────┤
│ 0       │ 0FFFFFF8 │ Réservé (type de média)         │
│ 1       │ 0FFFFFFF │ Réservé (fin de chaîne)         │
│ 2       │ 0FFFFFFF │ Répertoire racine (fin)         │
│ 3       │ 00000005 │ PHOTO.JPG commence ici → va au 5│
│ 4       │ 00000000 │ Cluster libre (vide)            │
│ 5       │ 00000007 │ Suite de PHOTO.JPG → va au 7    │
│ 6       │ 00000000 │ Cluster libre                   │
│ 7       │ 0FFFFFFF │ Fin de PHOTO.JPG (EOF)          │
│ ...     │ ...      │ ...                             │
└─────────┴──────────┴─────────────────────────────────┘

Donc PHOTO.JPG utilise : cluster 3 → 5 → 7 (fin)
```

### 3.2 - Format d'une entrée FAT32

Chaque entrée = **4 bytes (32 bits)**

```
┌─────────┬─────────┬─────────┬─────────┐
│ Byte 3  │ Byte 2  │ Byte 1  │ Byte 0  │
│ (MSB)   │         │         │ (LSB)   │
└─────────┴─────────┴─────────┴─────────┘
    ↑                               ↑
    └─ Bits 28-31 : Réservés        └─ Bits 0-27 : Numéro de cluster

IMPORTANT : Seuls les 28 bits de poids faible sont utilisés !
Masque à appliquer : valeur & 0x0FFFFFFF
```

### 3.3 - Valeurs spéciales dans la FAT

| Valeur (Hex)      | Signification                                    |
|-------------------|--------------------------------------------------|
| 0x00000000        | Cluster libre (disponible)                       |
| 0x00000001        | Réservé (invalide)                               |
| 0x00000002-0x0FFFFFEF | Numéro du cluster suivant dans la chaîne     |
| 0x0FFFFFF0-0x0FFFFFF6 | Réservé                                      |
| 0x0FFFFFF7        | Cluster défectueux (bad sector)                  |
| 0x0FFFFFF8-0x0FFFFFFF | Fin de fichier (EOF - End Of File)           |

### 3.4 - Calculs pour lire la FAT

```
Position d'une entrée FAT pour le cluster N :

fat_entry_offset = fat_start + (N × 4)

Où :
- fat_start = reserved_sectors × bytes_per_sector
- N = numéro du cluster (≥ 2)
- × 4 car chaque entrée = 4 bytes

Exemple pour votre disque (cluster 5) :
fat_entry_offset = 16384 + (5 × 4) = 16384 + 20 = 16404 bytes
```

### 3.5 - Algorithme pour lire un fichier complet

```
1. Trouver le premier cluster du fichier (depuis l'entrée de répertoire)
2. cluster_actuel = premier_cluster

3. RÉPÉTER :
   a. Lire les données du cluster_actuel
   b. Aller lire l'entrée FAT[cluster_actuel]
   c. valeur = FAT[cluster_actuel] & 0x0FFFFFFF
   
   d. SI valeur ≥ 0x0FFFFFF8 :
         → FIN (c'était le dernier cluster)
      SINON :
         → cluster_actuel = valeur
         → Retour en 3.a
```

---

## 📁 PARTIE 4 : LE RÉPERTOIRE RACINE (CLUSTER 2)

### 4.1 - Position et taille

```
Position du cluster 2 :
cluster_offset = data_offset + ((2 - 2) × sectors_per_cluster × bytes_per_sector)
               = 532480 + (0 × 1 × 512)
               = 532480 bytes

Taille du cluster :
cluster_size = 1 × 512 = 512 bytes

Donc le répertoire racine = bytes 532480 à 532991 de l'image
```

### 4.2 - Structure d'une entrée de répertoire (32 bytes)

| Offset | Taille | Nom Champ             | Type    | Description                                    |
|--------|--------|-----------------------|---------|------------------------------------------------|
| 0-10   | 11 B   | name                  | char[11]| Nom au format 8.3 (8 chars + 3 ext)            |
| 11     | 1 B    | attributes            | u8      | Attributs du fichier (voir tableau ci-dessous) |
| 12     | 1 B    | reserved              | u8      | Réservé pour Windows NT                        |
| 13     | 1 B    | creation_time_tenth   | u8      | Dixièmes de seconde de création (0-199)        |
| 14-15  | 2 B    | creation_time         | u16     | Heure de création (format DOS)                 |
| 16-17  | 2 B    | creation_date         | u16     | Date de création (format DOS)                  |
| 18-19  | 2 B    | last_access_date      | u16     | Date du dernier accès                          |
| 20-21  | 2 B    | first_cluster_high    | u16     | 16 bits de poids fort du cluster               |
| 22-23  | 2 B    | last_write_time       | u16     | Heure de dernière modification                 |
| 24-25  | 2 B    | last_write_date       | u16     | Date de dernière modification                  |
| 26-27  | 2 B    | first_cluster_low     | u16     | 16 bits de poids faible du cluster             |
| 28-31  | 4 B    | file_size             | u32     | Taille du fichier en bytes                     |

### 4.3 - Attributs (Byte 11)

| Bit | Valeur | Nom         | Description                                    |
|-----|--------|-------------|------------------------------------------------|
| 0   | 0x01   | READ_ONLY   | Fichier en lecture seule                       |
| 1   | 0x02   | HIDDEN      | Fichier caché                                  |
| 2   | 0x04   | SYSTEM      | Fichier système                                |
| 3   | 0x08   | VOLUME_LABEL| Label du volume (nom du disque)                |
| 4   | 0x10   | DIRECTORY   | C'est un répertoire (dossier)                  |
| 5   | 0x20   | ARCHIVE     | Fichier d'archive (fichier normal modifié)     |
| 6-7 | 0x40-0x80 | Inutilisé | Réservés                                       |

#### Combinaisons spéciales
- `0x0F` (tous les bits 0-3) = Entrée LFN (Long File Name - noms longs)
- `0x08` = Volume label uniquement
- `0x10` = Répertoire
- `0x20` = Fichier normal

#### Comment tester en Rust
```rust
if attributes & 0x10 != 0 {
    // C'est un répertoire
}
if attributes & 0x08 != 0 {
    // C'est le label du volume
}
```

### 4.4 - Format du nom (Bytes 0-10)

Le nom utilise le format **8.3** :
- 8 caractères pour le nom
- 3 caractères pour l'extension
- Pas de point '.' dans le tableau
- Rempli avec des espaces (0x20)

```
Exemples :

Nom réel         | Stockage dans l'entrée (11 bytes)
-----------------+----------------------------------
"README.TXT"     | [52 45 41 44 4D 45 20 20 20 54 58 54]
                 |  R  E  A  D  M  E  _  _  _  T  X  T
                 
"PHOTO.JPG"      | [50 48 4F 54 4F 20 20 20 20 4A 50 47]
                 |  P  H  O  T  O  _  _  _  _  J  P  G
                 
"AUTOEXEC.BAT"   | [41 55 54 4F 45 58 45 43 20 42 41 54]
                 |  A  U  T  O  E  X  E  C  _  B  A  T
                 
"A"              | [41 20 20 20 20 20 20 20 20 20 20 20]
                 |  A  _  _  _  _  _  _  _  _  _  _  _

"DOSSIER"        | [44 4F 53 53 49 45 52 20 20 20 20 20]
(répertoire)     |  D  O  S  S  I  E  R  _  _  _  _  _
```

### 4.5 - Valeurs spéciales du premier byte (Byte 0)

| Valeur | Signification                                    |
|--------|--------------------------------------------------|
| 0x00   | Cette entrée et toutes les suivantes sont vides (fin du répertoire) |
| 0x05   | Le premier caractère est vraiment 0xE5 (Kanji)  |
| 0xE5   | Entrée supprimée (fichier effacé)               |
| 0x2E   | Entrée "." (répertoire actuel) ou ".." (parent) |

### 4.6 - Reconstruction du numéro de cluster

Le numéro de cluster est stocké en **2 parties de 16 bits** :

```
first_cluster_high (bytes 20-21) : 16 bits de poids fort
first_cluster_low  (bytes 26-27) : 16 bits de poids faible

Exemple :
first_cluster_high = 0x0000 (bytes : 00 00)
first_cluster_low  = 0x0005 (bytes : 05 00)

Calcul :
cluster_high = u16::from_le_bytes([00, 00]) = 0
cluster_low  = u16::from_le_bytes([05, 00]) = 5

first_cluster = (cluster_high << 16) | cluster_low
              = (0 << 16) | 5
              = 0x00000000 | 0x00000005
              = 0x00000005
              = 5

Le fichier commence au cluster 5 !
```

**Pourquoi en 2 parties ?**
- Compatibilité avec FAT16 qui n'utilisait que 16 bits
- FAT32 a ajouté les 16 bits supplémentaires (high) plus tard

### 4.7 - Format des dates et heures DOS

#### Format de l'heure (16 bits)
```
Bits 15-11 : Heures (0-23)
Bits 10-5  : Minutes (0-59)
Bits 4-0   : Secondes / 2 (0-29, donc 0-58 secondes)

Exemple : 0x8C65 = 1000 1100 0110 0101
Heures   = 10001 = 17
Minutes  = 100011 = 35
Secondes = 00101 × 2 = 10

→ 17:35:10
```

#### Format de la date (16 bits)
```
Bits 15-9 : Année depuis 1980 (0-127, donc 1980-2107)
Bits 8-5  : Mois (1-12)
Bits 4-0  : Jour (1-31)

Exemple : 0x5B6D = 0101 1011 0110 1101
Année  = 0101101 = 45 → 1980 + 45 = 2025
Mois   = 1011 = 11 (novembre)
Jour   = 01101 = 13

→ 13/11/2025
```

---

## 🔍 PARTIE 5 : EXEMPLE CONCRET DE LECTURE

### 5.1 - Votre exemple : "MYDISK" (Label du volume)

```
Bytes bruts du cluster racine (premiers 32 bytes) :
[4D, 59, 44, 49, 53, 4B, 20, 20, 20, 20, 20, 08, 00, 00, 
 CF, 7B, 6D, 5B, 6D, 5B, 00, 00, CF, 7B, 6D, 5B, 00, 00, 
 00, 00, 00, 00]
```

#### Décodage

| Offset | Bytes          | Champ                 | Valeur Décodée     |
|--------|----------------|-----------------------|--------------------|
| 0-10   | 4D 59 44 49 53 4B 20 20 20 20 20 | name | "MYDISK     " |
| 11     | 08             | attributes            | 0x08 = Volume Label|
| 12     | 00             | reserved              | 0                  |
| 13     | 00             | creation_time_tenth   | 0                  |
| 14-15  | CF 7B          | creation_time         | 0x7BCF             |
| 16-17  | 6D 5B          | creation_date         | 0x5B6D             |
| 18-19  | 6D 5B          | last_access_date      | 0x5B6D             |
| 20-21  | 00 00          | first_cluster_high    | 0                  |
| 22-23  | CF 7B          | last_write_time       | 0x7BCF             |
| 24-25  | 6D 5B          | last_write_date       | 0x5B6D             |
| 26-27  | 00 00          | first_cluster_low     | 0                  |
| 28-31  | 00 00 00 00    | file_size             | 0                  |

#### Interprétation
- **Nom** : "MYDISK" (label du disque, pas un fichier)
- **Attributs** : 0x08 = Volume Label → À ignorer dans la liste des fichiers
- **Date de création** : 13/11/2025
- **Heure de création** : 15:30:31 (environ)
- **Pas de cluster** : Le label n'a pas de données associées
- **Taille** : 0 bytes

### 5.2 - Exemple d'un vrai fichier

```
Supposons la deuxième entrée (bytes 32-63) :

[52, 45, 41, 44, 4D, 45, 20, 20, 20, 54, 58, 54, 20, 00, 
 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 00, 
 03, 00, 00, 00, 00, 02, 00, 00]
```

#### Décodage

| Offset | Bytes          | Champ                 | Valeur Décodée     |
|--------|----------------|-----------------------|--------------------|
| 0-10   | 52 45 41 44 4D 45 20 20 20 54 58 54 | name | "README  TXT" → "README.TXT" |
| 11     | 20             | attributes            | 0x20 = Archive (fichier normal) |
| 20-21  | 00 00          | first_cluster_high    | 0                  |
| 26-27  | 03 00          | first_cluster_low     | 3                  |
| 28-31  | 00 02 00 00    | file_size             | 512 bytes          |

#### Interprétation
- **Nom** : "README.TXT"
- **Type** : Fichier normal (0x20)
- **Premier cluster** : 3
- **Taille** : 512 bytes (exactement 1 cluster)

#### Pour lire ce fichier
1. Aller au cluster 3 : offset = 532480 + ((3-2) × 512) = 532992
2. Lire 512 bytes depuis l'offset 532992
3. Vérifier la FAT[3] : si EOF (≥ 0x0FFFFFF8), c'est fini, sinon continuer

---

## 🧮 PARTIE 6 : TOUTES LES FORMULES DE CALCUL

### 6.1 - Formules de base

```
1. Taille d'un secteur :
   bytes_per_sector = u16::from_le_bytes(header.bytes_per_sector)

2. Taille d'un cluster :
   cluster_size = sectors_per_cluster × bytes_per_sector

3. Nombre de clusters de données :
   data_sectors = total_sectors - reserved_sectors - (num_fats × sectors_per_fat)
   total_clusters = data_sectors / sectors_per_cluster

4. Taille totale du disque :
   disk_size = total_sectors × bytes_per_sector
```

### 6.2 - Formules de position

```
5. Position du début de la FAT #1 :
   fat_offset = reserved_sectors × bytes_per_sector

6. Position du début de la FAT #2 :
   fat2_offset = fat_offset + (sectors_per_fat × bytes_per_sector)

7. Position du début de la zone de données :
   data_offset = reserved_sectors × bytes_per_sector 
               + (num_fats × sectors_per_fat × bytes_per_sector)
   
   OU (équivalent) :
   data_offset = (reserved_sectors + num_fats × sectors_per_fat) × bytes_per_sector

8. Position d'un cluster N :
   cluster_offset = data_offset + ((N - 2) × sectors_per_cluster × bytes_per_sector)
   
   Note : -2 car les clusters commencent à 2 (0 et 1 sont réservés)

9. Position d'une entrée FAT :
   fat_entry_offset = fat_offset + (cluster_number × 4)
```

### 6.3 - Formules pour les fichiers

```
10. Nombre de clusters nécessaires pour un fichier :
    clusters_needed = (file_size + cluster_size - 1) / cluster_size
    
    Exemple : fichier de 1000 bytes, clusters de 512 bytes
    clusters_needed = (1000 + 512 - 1) / 512 = 1511 / 512 = 2.95... = 3 clusters

11. Espace gaspillé (slack space) :
    slack = (clusters_needed × cluster_size) - file_size
    
    Exemple : 3 clusters de 512 = 1536 bytes pour un fichier de 1000 bytes
    slack = 1536 - 1000 = 536 bytes perdus

12. Espace libre sur le disque :
    free_clusters = nombre de valeurs 0x00000000 dans la FAT
    free_space = free_clusters × cluster_size
```

---

## 📊 PARTIE 7 : TABLEAU RÉCAPITULATIF DE VOTRE DISQUE

### 7.1 - Caractéristiques générales

| Propriété                | Valeur        | Calcul/Notes                           |
|--------------------------|---------------|----------------------------------------|
| Type de système          | FAT32         | Version 0.0                            |
| Label du volume          | MYDISK        | Stocké dans le répertoire racine       |
| Taille totale            | 33554432 B    | 65536 secteurs × 512 bytes = 32 MiB    |
| Taille d'un secteur      | 512 B         | Standard                               |
| Secteurs par cluster     | 1             | cluster_size = 512 bytes               |
| Secteurs réservés        | 32            | 16384 bytes avant la FAT               |
| Nombre de FAT            | 2             | Redondance                             |
| Secteurs par FAT         | 504           | 258048 bytes par FAT                   |
| Cluster du répertoire racine | 2         | Standard FAT32                         |
| Secteur FSInfo           | 1             | Infos sur l'espace libre               |
| Backup boot sector       | 6             | Copie du secteur 0                     |

### 7.2 - Carte mémoire du disque

| Zone                     | Début (bytes) | Fin (bytes) | Taille (bytes) | Taille (KiB) |
|--------------------------|---------------|-------------|----------------|--------------|
| Boot Sector              | 0             | 511         | 512            | 0.5          |
| Secteurs réservés        | 512           | 16383       | 15872          | 15.5         |
| FAT #1                   | 16384         | 274431      | 258048         | 252          |
| FAT #2                   | 274432        | 532479      | 258048         | 252          |
| Zone de données          | 532480        | 33554431    | 33021952       | 32256        |
| **TOTAL**                | **0**         | **33554431**| **33554432**   | **32768**    |

### 7.3 - Statistiques des clusters

| Statistique              | Valeur        | Calcul                                 |
|--------------------------|---------------|----------------------------------------|
| Total de clusters        | 64512         | (65536-32-1008) / 1 = 64496            |
| Premier cluster de données | 2           | Toujours 2 en FAT32                    |
| Dernier cluster          | 64513         | 2 + 64512 - 1                          |
| Clusters réservés FAT    | 2             | Clusters 0 et 1                        |
| Entrées par FAT          | 64512         | 258048 / 4                             |

---

## 🎓 PARTIE 8 : ALGORITHMES DÉTAILLÉS

### 8.1 - Algorithme : Lire une entrée FAT

```
FONCTION read_fat_entry(img, head, cluster_num):
    DÉBUT
        // Calculer la position de l'entrée
        fat_offset ← reserved_sectors × bytes_per_sector
        entry_offset ← fat_offset + (cluster_num × 4)
        
        // Lire 4 bytes en little-endian
        byte0 ← img[entry_offset]
        byte1 ← img[entry_offset + 1]
        byte2 ← img[entry_offset + 2]
        byte3 ← img[entry_offset + 3]
        
        // Reconstruire le u32
        value ← byte0 | (byte1 << 8) | (byte2 << 16) | (byte3 << 24)
        
        // Masquer les 4 bits de poids fort
        value ← value & 0x0FFFFFFF
        
        RETOURNER value
    FIN
```

### 8.2 - Algorithme : Lire un fichier complet

```
FONCTION read_file(img, head, fat32, first_cluster, file_size):
    DÉBUT
        buffer ← tableau vide
        cluster_actuel ← first_cluster
        bytes_lus ← 0
        
        TANT QUE bytes_lus < file_size FAIRE
            // Calculer position du cluster
            cluster_offset ← calculate_cluster_offset(head, fat32, cluster_actuel)
            cluster_size ← calculate_cluster_size(head)
            
            // Combien de bytes lire dans ce cluster ?
            bytes_restants ← file_size - bytes_lus
            bytes_a_lire ← MIN(cluster_size, bytes_restants)
            
            // Lire les données
            données ← img[cluster_offset .. cluster_offset + bytes_a_lire]
            buffer.append(données)
            bytes_lus ← bytes_lus + bytes_a_lire
            
            // Trouver le cluster suivant via la FAT
            fat_entry ← read_fat_entry(img, head, cluster_actuel)
            
            SI fat_entry ≥ 0x0FFFFFF8 ALORS
                // Fin de fichier
                SORTIR DE LA BOUCLE
            SINON
                cluster_actuel ← fat_entry
            FIN SI
        FIN TANT QUE
        
        RETOURNER buffer
    FIN
```

### 8.3 - Algorithme : Lister un répertoire

```
FONCTION list_directory(img, head, fat32, dir_cluster):
    DÉBUT
        fichiers ← liste vide
        cluster_actuel ← dir_cluster
        
        RÉPÉTER
            // Lire le cluster du répertoire
            cluster_offset ← calculate_cluster_offset(head, fat32, cluster_actuel)
            cluster_size ← calculate_cluster_size(head)
            cluster_data ← img[cluster_offset .. cluster_offset + cluster_size]
            
            // Parcourir par blocs de 32 bytes
            POUR i DE 0 À cluster_size PAR PAS DE 32 FAIRE
                entry_data ← cluster_data[i .. i+32]
                
                // Vérifier le premier byte
                SI entry_data[0] = 0x00 ALORS
                    // Plus d'entrées
                    RETOURNER fichiers
                FIN SI
                
                SI entry_data[0] = 0xE5 ALORS
                    // Entrée supprimée, passer à la suivante
                    CONTINUER
                FIN SI
                
                SI entry_data[0] = 0x2E ALORS
                    // Entrée . ou .., ignorer
                    CONTINUER
                FIN SI
                
                // Parser l'entrée
                entry ← parse_directory_entry(entry_data)
                
                // Ignorer le label du volume
                SI entry.attributes = 0x08 ALORS
                    CONTINUER
                FIN SI
                
                // Ajouter à la liste
                fichiers.append(entry)
            FIN POUR
            
            // Vérifier s'il y a un cluster suivant
            fat_entry ← read_fat_entry(img, head, cluster_actuel)
            
            SI fat_entry ≥ 0x0FFFFFF8 ALORS
                // Fin du répertoire
                SORTIR
            SINON
                cluster_actuel ← fat_entry
            FIN SI
        JUSQU'À FAUX
        
        RETOURNER fichiers
    FIN
```

### 8.4 - Algorithme : Parser une entrée de répertoire

```
FONCTION parse_directory_entry(data):
    DÉBUT
        entry ← nouvelle DirectoryEntry
        
        // Nom (11 bytes)
        entry.name ← data[0..11]
        
        // Attributs (1 byte)
        entry.attributes ← data[11]
        
        // Cluster (2 parties de 2 bytes)
        cluster_high ← data[20] | (data[21] << 8)
        cluster_low  ← data[26] | (data[27] << 8)
        entry.first_cluster ← (cluster_high << 16) | cluster_low
        
        // Taille (4 bytes)
        entry.file_size ← data[28] | (data[29] << 8) | 
                          (data[30] << 16) | (data[31] << 24)
        
        RETOURNER entry
    FIN
```

---

## 🔧 PARTIE 9 : CONSEILS DE DÉBOGAGE

### 9.1 - Vérifications à faire

```
✅ Checklist de validation :

1. Boot Sector :
   □ Signature de boot = 0x55AA aux bytes 510-511
   □ bytes_per_sector = 512 (ou 1024, 2048, 4096)
   □ sectors_per_cluster = puissance de 2 (1, 2, 4, 8, ...)
   □ num_fats = 2
   □ root_cluster = 2

2. Calculs :
   □ fat_offset = reserved_sectors × 512
   □ data_offset > fat_offset + (2 × sectors_per_fat × 512)
   □ cluster_offset pour cluster 2 = data_offset

3. Répertoire :
   □ Première entrée peut être un volume label (attr = 0x08)
   □ Entrées se terminent par byte 0x00
   □ Les noms sont en majuscules ASCII

4. FAT :
   □ FAT[0] = 0x0FFFFFF8 (type de média)
   □ FAT[1] = 0x0FFFFFFF (EOF)
   □ FAT[2] = généralement EOF (répertoire racine = 1 cluster)
```

### 9.2 - Affichages de débogage utiles

```rust
// Afficher une entrée de répertoire complète
println!("Entrée {} :", index);
println!("  Bytes bruts : {:02X?}", entry_data);
println!("  Nom : {:?}", String::from_utf8_lossy(&entry.name));
println!("  Attributs : 0x{:02X}", entry.attributes);
println!("  Cluster : {}", first_cluster);
println!("  Taille : {} bytes", file_size);

// Afficher une portion de la FAT
for i in 0..10 {
    let value = read_fat_entry(img, head, i);
    println!("FAT[{}] = 0x{:08X}", i, value);
}

// Afficher les premiers bytes d'un cluster
let cluster_data = read_cluster(img, head, fat32, cluster_num);
println!("Cluster {} : {:02X?}", cluster_num, &cluster_data[0..64]);
```

---

## 📚 PARTIE 10 : GLOSSAIRE

| Terme            | Définition                                                           |
|------------------|----------------------------------------------------------------------|
| **Secteur**      | Plus petite unité adressable sur un disque (512 bytes standard)     |
| **Cluster**      | Groupe de secteurs, unité d'allocation (1 secteur = 512 bytes ici)  |
| **FAT**          | File Allocation Table - table qui indique où sont les fichiers      |
| **Boot Sector**  | Premier secteur contenant les infos du système de fichiers          |
| **EOF**          | End Of File - marque la fin d'un fichier dans la FAT                |
| **Little Endian**| Format où le byte de poids faible est en premier (Intel/x86)        |
| **Big Endian**   | Format où le byte de poids fort est en premier (Motorola)           |
| **Slack Space**  | Espace gaspillé dans le dernier cluster d'un fichier                |
| **Volume Label** | Nom du disque (ex: "MYDISK")                                         |
| **8.3 Format**   | Format de nom: 8 chars + 3 d'extension (ex: "README.TXT")           |
| **LFN**          | Long File Name - support des noms longs (> 8.3)                     |
| **CHS**          | Cylinder-Head-Sector - ancienne méthode d'adressage disque          |
| **LBA**          | Logical Block Addressing - méthode moderne d'adressage               |
| **FSInfo**       | Secteur contenant des infos sur l'espace libre                      |

---

## 📖 PARTIE 11 : EXEMPLES DE CODE RUST

### 11.1 - Structures de base

```rust
pub struct HeadBootSector {
    pub jump: [u8; 3],
    pub oem_name: [u8; 8],
    pub bytes_per_sector: [u8; 2],
    pub sectors_cluster: [u8; 1],
    pub reserved_sectors: [u8; 2],
    pub num_fats: [u8; 1],
}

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

pub struct DirectoryEntry {
    pub name: [u8; 11],
    pub attributes: u8,
    pub first_cluster_high: [u8; 2],
    pub first_cluster_low: [u8; 2],
    pub file_size: [u8; 4],
}
```

### 11.2 - Fonction de calcul de position

```rust
pub fn calculate_cluster_offset(head: &HeadBootSector, fat32: &FAT32, cluster_num: u32) -> u32 {
    let reserved_sectors = u16::from_le_bytes(head.reserved_sectors) as u32;
    let bytes_per_sector = u16::from_le_bytes(head.bytes_per_sector) as u32;
    let num_fats = head.num_fats[0] as u32;
    let sectors_per_fat = u32::from_le_bytes(fat32.sectors_per_fat);
    let sectors_per_cluster = head.sectors_cluster[0] as u32;
    
    let data_offset = reserved_sectors * bytes_per_sector 
                    + (num_fats * sectors_per_fat * bytes_per_sector);
    
    data_offset + ((cluster_num - 2) * sectors_per_cluster * bytes_per_sector)
}
```

### 11.3 - Fonction de parsing d'entrée

```rust
pub fn parse_directory_entry(data: &[u8]) -> DirectoryEntry {
    DirectoryEntry {
        name: data[0..11].try_into().unwrap(),
        attributes: data[11],
        first_cluster_high: data[20..22].try_into().unwrap(),
        first_cluster_low: data[26..28].try_into().unwrap(),
        file_size: data[28..32].try_into().unwrap(),
    }
}
```

### 11.4 - Boucle de lecture du répertoire

```rust
// Lire le cluster racine
let root_cluster = u32::from_le_bytes(fat32.root_cluster);
let cluster_offset = calculate_cluster_offset(&head, &fat32, root_cluster) as usize;
let cluster_size = calculate_cluster_size(&head) as usize;
let root_data = &img[cluster_offset..cluster_offset + cluster_size];

// Parcourir les entrées
for i in (0..root_data.len()).step_by(32) {
    if i + 32 > root_data.len() {
        break;
    }
    
    let entry_data = &root_data[i..i+32];
    
    // Vérifications
    if entry_data[0] == 0x00 { break; }
    if entry_data[0] == 0xE5 { continue; }
    if entry_data[0] == 0x2E { continue; }
    
    // Parser
    let entry = parse_directory_entry(entry_data);
    
    // Ignorer volume label
    if entry.attributes == 0x08 {
        continue;
    }
    
    // Reconstruire le cluster
    let cluster_high = u16::from_le_bytes(entry.first_cluster_high) as u32;
    let cluster_low = u16::from_le_bytes(entry.first_cluster_low) as u32;
    let first_cluster = (cluster_high << 16) | cluster_low;
    
    // Taille
    let file_size = u32::from_le_bytes(entry.file_size);
    
    // Nom
    let name = String::from_utf8_lossy(&entry.name);
    
    // Type
    let file_type = if entry.attributes & 0x10 != 0 {
        "📁 DOSSIER"
    } else {
        "📄 FICHIER"
    };
    
    println!("{} : {} (cluster: {}, taille: {} bytes)", 
             file_type, name.trim(), first_cluster, file_size);
}
```

---

**Fin du guide complet FAT32** 🎉

Ce document contient toutes les informations nécessaires pour comprendre et implémenter un parser FAT32 en Rust !
