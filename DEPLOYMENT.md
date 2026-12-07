# Pad-Drive — déploiement rapide

**Cible : Debian, OpenSSH/SFTP local, Nginx et systemd.** Le nom affiché est Pad-Drive ; les binaires, comptes, chemins et service conservent le nom technique `glassftp`.

**État : qualification sur le serveur de production encore nécessaire.** Ce guide résume l’installation ; la [procédure Debian détaillée](docs/DEPLOYMENT.md) couvre les comptes, le confinement SFTP et le réseau.

## 1. Préparer

- Installer Rust **≥ 1.92**, un compilateur C, `pkg-config`, OpenSSH, Nginx et SQLite sur le serveur cible.
- Depuis la racine du dépôt, compiler **sur Linux pour l’architecture du serveur** :

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked --root .tools
bash scripts/build-web.sh
cargo build --locked --release -p glassftp-server
```

À la première installation, suivre les **sections 2 à 4** du [guide détaillé](docs/DEPLOYMENT.md#2-séparer-les-comptes-et-répertoires) : créer les comptes `glassftp` et `glassftp-sftp`, préparer les répertoires, installer le binaire et `dist/`, puis configurer OpenSSH et les secrets. Le SFTP doit proposer les extensions `fsync@openssh.com` et `posix-rename@openssh.com`.

## 2. Configurer

Adapter [.env.example](.env.example) dans **`/etc/glassftp/glassftp.env`** :

| Variables | Valeurs attendues |
| --- | --- |
| `APP_HOST`, `APP_PORT` | `127.0.0.1`, `8080`. |
| `APP_BASE_URL` | Origine HTTPS exacte, par exemple `https://drive.equipe.lan`, sans sous-chemin. |
| `ASSET_DIRECTORY` | `/opt/glassftp/dist`. |
| `DATABASE_PATH` | `/var/lib/glassftp/metadata.sqlite`. |
| `SFTP_HOST`, `SFTP_PORT`, `SFTP_USERNAME` | `127.0.0.1`, `22`, `glassftp-sftp` pour le profil fourni. |
| `SFTP_ROOT` | `/shared` dans le chroot, soit `/srv/glassftp/shared` côté Debian. |
| `SFTP_PASSWORD_FILE` | `/etc/glassftp/sftp-password`, contenant uniquement le mot de passe du compte SFTP. |
| `SFTP_HOST_KEY_SHA256` | Empreinte vérifiée directement sur le serveur SSH. |

Le fichier d’environnement et celui du mot de passe doivent appartenir à `root:glassftp`, mode **0640**. Le programme ne charge pas automatiquement `.env` : le service systemd charge le fichier ci-dessus. Le profil fourni autorise uniquement un SFTP local.

## 3. Démarrer et ouvrir l’accès

```sh
sudo install -m 0644 deploy/systemd/glassftp.service /etc/systemd/system/glassftp.service
sudo systemctl daemon-reload
sudo systemctl enable --now glassftp
sudo journalctl -u glassftp -n 50 --no-pager
```

Adapter puis installer [le modèle Nginx](deploy/nginx/glassftp.conf) : nom DNS correspondant à `APP_BASE_URL`, certificat reconnu, chemins TLS et sous-réseau de l’équipe. Conserver le proxy vers `127.0.0.1:8080` et le buffering désactivé pour les transferts et événements SSE. Valider avec `sudo nginx -t`, puis recharger Nginx.

L’accès est réservé au LAN/VPN autorisé via HTTPS. **Aucun compte utilisateur n’est présent : toute personne ayant accès à l’interface dispose du stockage partagé.**

## 4. Vérifier, mettre à jour et sauvegarder

Depuis un poste autorisé, remplacer le domaine et vérifier :

```sh
curl --fail https://drive.equipe.lan/health
```

Importer, télécharger puis supprimer un fichier de recette ; vérifier sa restauration depuis la corbeille. Le succès de `/health` ne remplace pas ces essais SFTP.

Pour une mise à jour : compiler la nouvelle version dans un autre dossier, sauvegarder, arrêter `glassftp`, remplacer **ensemble** `/opt/glassftp/bin/glassftp-server` et `/opt/glassftp/dist/`, puis lancer `sudo systemctl start glassftp` et refaire les essais. Conserver le binaire et les assets précédents pour revenir en arrière ; restaurer l’état si son format est devenu incompatible.

**Sauvegarde :** fichiers SFTP, y compris `.glassftp/`, métadonnées SQLite, configuration et secrets. Pour une copie cohérente, arrêter le service et les écritures SFTP externes ; ne pas copier seulement le fichier SQLite actif en ignorant son WAL. Détails : [sauvegarde et restauration](docs/DEPLOYMENT.md#sauvegarder-restaurer-et-mettre-à-jour).
