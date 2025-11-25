#!/bin/bash

# Nom de l'image
IMAGE="test_fat32_avec_fichiers.img"
MOUNT_POINT="/mnt/fat32test"

# Créer l'image
echo "📦 Création de l'image..."
dd if=/dev/zero of="$IMAGE" bs=1M count=32 status=progress

# Formater
echo "💾 Formatage en FAT32..."
mkfs.vfat -F 32 -n "TESTDISK" "$IMAGE"

# Créer le point de montage
sudo mkdir -p "$MOUNT_POINT"

# Monter
echo "📂 Montage de l'image..."
sudo mount -o loop "$IMAGE" "$MOUNT_POINT"

# Ajouter des fichiers
echo "📝 Ajout des fichiers de test..."
echo "Bienvenue dans le TP FAT32 en Rust!" | sudo tee "$MOUNT_POINT/README.TXT" > /dev/null
echo "Hello World!" | sudo tee "$MOUNT_POINT/HELLO.TXT" > /dev/null
echo "Ce fichier fait plus d'un cluster" | sudo tee "$MOUNT_POINT/LARGE.TXT" > /dev/null

# Fichier binaire
sudo dd if=/dev/urandom of="$MOUNT_POINT/BINARY.DAT" bs=512 count=3 status=none

# Créer des dossiers
sudo mkdir "$MOUNT_POINT/DOCS"
sudo mkdir "$MOUNT_POINT/DATA"

# Fichiers dans les dossiers
echo "Documentation" | sudo tee "$MOUNT_POINT/DOCS/INFO.TXT" > /dev/null
echo "Données" | sudo tee "$MOUNT_POINT/DATA/VALUES.TXT" > /dev/null

# Lister le contenu
echo ""
echo "✅ Contenu de l'image :"
ls -lah "$MOUNT_POINT/"
echo ""
ls -lah "$MOUNT_POINT/DOCS/"
echo ""
ls -lah "$MOUNT_POINT/DATA/"

# Démonter
echo ""
echo "🔓 Démontage..."
sudo umount "$MOUNT_POINT"

echo "✅ Image créée : $IMAGE"
echo "📍 Taille : $(du -h $IMAGE | cut -f1)"
