# Pad-Drive — déploiement rapide

**Cible : Debian, OpenSSH/SFTP local, Nginx et systemd.** Le nom affiché est Pad-Drive ; les binaires, comptes, chemins et service conservent le nom technique `glassftp`.

**État : qualification sur le serveur de production encore nécessaire.** Ce guide résume l’installation ; la [procédure Debian détaillée](docs/DEPLOYMENT.md) couvre les comptes, le confinement SFTP et le réseau.

## 1. Préparer

**Si vous compilez sur Mac pour déployer sur Debian x86_64 :** installer et démarrer Docker Desktop sur le Mac, puis lancer `bash scripts/build-debian.sh` depuis le dépôt. Le dossier à transférer est **`target/debian-x86_64/`**, contenant `bin/glassftp-server` et `dist/`. Rust et les outils de compilation sont installés dans le conteneur de build ; Docker et Rust ne sont pas nécessaires sur le serveur pour exécuter ce résultat. Suivre le [parcours Mac → Debian](docs/DEPLOYMENT.md#compiler-sur-macos-et-déployer-sur-debian-x86_64) pour une mise à jour. La cible de ce build est Debian 12/13 x86_64.

**Si vous compilez directement sur Debian :**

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
ù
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

## 4. Vérifier

Depuis un poste autorisé, remplacer le domaine et vérifier :

```sh
curl --fail https://drive.equipe.lan/health
```

Importer, télécharger puis supprimer un fichier de recette ; vérifier sa restauration depuis la corbeille. Le succès de `/health` ne remplace pas ces essais SFTP.

## 5. Mettre à jour une installation existante

**Depuis un Mac**, utiliser le [parcours Mac → Debian](docs/DEPLOYMENT.md#compiler-sur-macos-et-déployer-sur-debian-x86_64) : le fichier à installer est **`target/debian-x86_64/bin/glassftp-server`**, produit par `bash scripts/build-debian.sh`.

**Pour une compilation native sur Debian**, le fichier à copier dans `/opt/glassftp/bin/` est **`target/release/glassftp-server`**. Les commandes ci-dessous concernent ce second parcours. Ce fichier n’est pas livré dans Git : il faut le compiler. Le script `build-web.sh` compile uniquement l’interface et ne crée pas ce binaire serveur.

Récupérer les sources de la version souhaitée dans un dossier de travail sur le serveur Debian (ou sur une machine Linux de même architecture). Les commandes suivantes partent de ce dossier, **pas de `/opt/glassftp/bin`**. Remplacer le chemin d’exemple :

```sh
cd /chemin/vers/file-viewer
bash scripts/build-web.sh
cargo build --locked --release -p glassftp-server
ls -lh target/release/glassftp-server dist/index.html
```

Attendre la réussite des deux compilations. Les prérequis de la section 1 doivent déjà être installés. Un binaire compilé nativement pour macOS ne fonctionne pas sur Debian ; le script Docker produit, lui, un binaire Linux depuis le Mac.

| Résultat dans le dépôt après compilation | Destination sur le serveur |
| --- | --- |
| `target/release/glassftp-server` (fichier exécutable sans extension) | `/opt/glassftp/bin/glassftp-server` |
| Contenu complet de `dist/` (interface, JS, WASM, styles, polices) | `/opt/glassftp/dist/` |

Par exemple, si les sources sont dans `/home/admin/file-viewer`, le binaire se trouve dans `/home/admin/file-viewer/target/release/glassftp-server`. Si la compilation a lieu sur une autre machine Linux, transférer ce fichier **et** le dossier `dist/` sur le serveur avant de poursuivre.

Prévoir une interruption des transferts et sauvegarder les données selon la section 6. Ensuite, **depuis le dossier contenant `target/` et `dist/`, sur le serveur Debian**, exécuter les commandes ci-dessous dans l’ordre. Si une commande échoue, corriger l’erreur avant de poursuivre :

```sh
sudo systemctl stop glassftp
# Copie de la version installée pour pouvoir revenir en arrière.
sudo cp -a /opt/glassftp "/opt/glassftp-backup-$(date +%Y%m%d-%H%M%S)"
sudo install -o root -g root -m 0755 target/release/glassftp-server /opt/glassftp/bin/glassftp-server
sudo cp -r dist/. /opt/glassftp/dist/
sudo chown -R root:root /opt/glassftp/dist
sudo systemctl start glassftp
sudo systemctl status glassftp --no-pager
sudo journalctl -u glassftp -n 50 --no-pager
```

Remplacer ensemble le binaire et l’interface. Refaire le contrôle `/health` et les essais de la section 4, puis recharger la page du navigateur. Les comptes, OpenSSH et le fichier `/etc/glassftp/glassftp.env` n’ont pas à être recréés pour une mise à jour habituelle.

En cas d’échec, arrêter le service et réinstaller le binaire `bin/glassftp-server` et le contenu de `dist/` depuis le dossier `/opt/glassftp-backup-…` créé ci-dessus, puis redémarrer. Restaurer aussi les données sauvegardées si leur format est devenu incompatible. La copie de `/opt/glassftp` contient le programme, **pas les fichiers partagés ni la base SQLite**.

## 6. Sauvegarder les données

**Sauvegarde :** fichiers SFTP, y compris `.glassftp/`, métadonnées SQLite, configuration et secrets. Pour une copie cohérente, arrêter le service et les écritures SFTP externes ; ne pas copier seulement le fichier SQLite actif en ignorant son WAL. Détails : [sauvegarde et restauration](docs/DEPLOYMENT.md#sauvegarder-restaurer-et-mettre-à-jour).
