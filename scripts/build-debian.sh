#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."

if ! command -v docker >/dev/null 2>&1; then
  echo "Docker est requis : installez et démarrez Docker Desktop sur votre Mac." >&2
  exit 1
fi
if ! docker info >/dev/null 2>&1; then
  echo "Docker est inaccessible : démarrez Docker Desktop et vérifiez l’accès à son daemon." >&2
  exit 1
fi
if ! docker buildx version >/dev/null 2>&1; then
  echo "Docker Buildx est requis (inclus avec Docker Desktop)." >&2
  exit 1
fi

# A distinct output prevents accidentally deploying the native macOS binary.
docker buildx build \
  --platform linux/amd64 \
  --file deploy/Dockerfile.build \
  --output type=local,dest=target/debian-x86_64 \
  .

echo "Build Linux x86_64 terminé. Fichiers à transférer depuis votre Mac :"
echo "  Serveur   : $(pwd)/target/debian-x86_64/bin/glassftp-server"
echo "  Interface : $(pwd)/target/debian-x86_64/dist/"
echo "Installez le serveur sur Debian avec install -m 0755 pour conserver le droit d’exécution."
