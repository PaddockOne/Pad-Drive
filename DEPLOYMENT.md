# Pad-Drive — déploiement rapide

**Cible : Debian, OpenSSH/SFTP local, Nginx et systemd.** Le nom affiché est Pad-Drive ; les binaires, comptes, chemins et service conservent le nom technique `glassftp`.

Ce guide résume l’installation. La [procédure Debian détaillée](docs/DEPLOYMENT.md) couvre les comptes, le confinement SFTP et le réseau.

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

| Variables | Valeurs attendues |
| --- | --- |
| `APP_HOST`, `APP_PORT` | `127.0.0.1`, `8080`. |
| `APP_BASE_URL` | Origine HTTPS exacte, par exemple `https://drive.equipe.lan`, sans sous-chemin. |
| `GITHUB_CLIENT_ID`, `GITHUB_CLIENT_SECRET` | Mode autonome uniquement. Identifiants de la GitHub App. Déclarer le callback à l’adresse `APP_BASE_URL` suivie de `/api/auth/callback`. |
| `ASSET_DIRECTORY` | `/opt/glassftp/dist`. |
| `DATABASE_PATH` | `/var/lib/glassftp/metadata.sqlite`. |
| `SFTP_HOST`, `SFTP_PORT`, `SFTP_USERNAME` | `127.0.0.1`, `22`, `glassftp-sftp` pour le profil fourni. |
| `SFTP_ROOT` | `/shared` dans le chroot, soit `/srv/glassftp/shared` côté Debian. |
| `SFTP_PASSWORD_FILE` | `/etc/glassftp/sftp-password`, contenant uniquement le mot de passe du compte SFTP. |
| `SFTP_HOST_KEY_SHA256` | Empreinte vérifiée directement sur le serveur SSH. |

Le fichier d’environnement et celui du mot de passe doivent appartenir à `root:glassftp`, mode **0640**. Le programme ne charge pas automatiquement `.env` : le service systemd charge le fichier ci-dessus. Le profil fourni autorise uniquement un SFTP local.

### Connexion unique avec PadHub

Pour reprendre la session de la suite, préparer d’abord la [GitHub App de PadHub](../Pad-Hub/DEPLOYMENT.md). Dans PadHub, définir `PAD_SSO_DRIVE_ORIGIN` à l’origine exacte de `APP_BASE_URL` et `PAD_SSO_DRIVE_SECRET` à un secret aléatoire réservé à PadDrive (par exemple généré avec `openssl rand -hex 32`). PadHub fixe le retour à `/api/auth/callback`.

Dans `/etc/glassftp/glassftp.env`, ajouter `PAD_SSO_URL=https://hub.equipe.lan` et `PAD_SSO_SECRET` avec le même secret, de 32 à 128 caractères base64url. Si les deux services résident sur la même machine, `PAD_SSO_INTERNAL_URL=http://127.0.0.1:4100` permet au serveur de joindre directement le hub. Sinon, il utilise son adresse publique. Fournir des origines sans chemin, en HTTPS hors boucle locale. Le client Rust utilise les autorités publiques embarquées.

Le SSO prime sur les identifiants GitHub locaux. Une configuration partielle bloque le démarrage. Aucun changement de base. Redémarrer PadHub puis PadDrive selon leur procédure habituelle. Vérifier la connexion depuis PadHub, l’ouverture automatique de PadDrive et la fermeture de session depuis PadDrive. La sonde publique ne vérifie pas cette intégration. Pour revenir au mode autonome, rétablir les deux identifiants GitHub du service, retirer les trois variables `PAD_SSO_*` de PadDrive et le redémarrer.

## 3. Démarrer et ouvrir l’accès

```sh
sudo install -m 0644 deploy/systemd/glassftp.service /etc/systemd/system/glassftp.service
sudo systemctl daemon-reload
sudo systemctl enable --now glassftp
sudo journalctl -u glassftp -n 50 --no-pager
```

Adapter puis installer [le modèle Nginx](deploy/nginx/glassftp.conf) : nom DNS correspondant à `APP_BASE_URL`, certificat reconnu, chemins TLS et sous-réseau de l’équipe. Conserver le proxy vers `127.0.0.1:8080` et le buffering désactivé pour les transferts et événements SSE. Valider avec `sudo nginx -t`, puis recharger Nginx.

L’accès est réservé au LAN/VPN autorisé via HTTPS. L’accès aux fichiers exige également une connexion GitHub et une autorisation sur le dépôt de l’équipe.

## 4. Vérifier

Depuis un poste autorisé, remplacer le domaine et vérifier :

```sh
curl --fail https://drive.equipe.lan/health
```

Importer deux fichiers de recette. Vérifier un téléchargement individuel, puis sélectionner les deux fichiers et ouvrir l’archive ZIP téléchargée. Supprimer un fichier et vérifier sa restauration depuis la corbeille.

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

## Livraisons versionnées avec Pad-Suite

Pour une installation déjà préparée et prise en charge par le script central, lancer depuis le dépôt voisin `Pad-Suite` :

```sh
./redeploy.sh --release-plan releases/ma-livraison.json --dry-run drive
./redeploy.sh --release-plan releases/ma-livraison.json drive
```

Préparer l'entrée `drive` du plan selon le [guide des versions de Pad-Suite](../Pad-Suite/VERSIONING.md) : `major` pour une rupture, `minor` pour une fonctionnalité compatible, `patch` pour une correction ou maintenance. Python 3.9+ est requis sur le poste et le serveur, Git sur le poste. Le script calcule la version de livraison sous verrou, conserve les notes, la référence Git et les sources reçues, puis valide la livraison après la sonde de santé. Cette version est distincte des versions de paquets ; leurs manifestes ne sont pas réécrits.

Sauvegarder séparément `/var/www/.pad-suite-releases/`. Ne pas remettre ce registre à une ancienne version lors d'une restauration ; un numéro réservé après une tentative échouée reste consommé. La copie `.pad-suite-release.json` dans le dossier du domaine décrit le dernier succès. Les commandes manuelles de ce guide restent utiles pour la première installation et la reprise ; les livraisons habituelles passent par le script central.

## Mise à jour en mode autonome avec GitHub

Compléter `/etc/glassftp/glassftp.env` existant avec `GITHUB_CLIENT_ID` (commence par `Iv`) et `GITHUB_CLIENT_SECRET`, en conservant ses permissions `0640 root:glassftp`. `APP_BASE_URL` doit être l’origine HTTPS publique. Installer la GitHub App sur le dépôt privé `PaddockOne/Paddock-one` avec lecture des métadonnées ; déclarer le callback exact `https://drive.team-dev.local/api/auth/callback` (adapter au domaine).

**À faire une fois avant redéploiement :** l’ancien service bloque les connexions sortantes. Créer un drop-in avec `sudo systemctl edit glassftp` (adapter le nom du service) :

```ini
[Service]
IPAddressDeny=
IPAddressAllow=
```

Puis `sudo systemctl daemon-reload`. Le pare-feu sortant doit autoriser DNS et HTTPS vers `github.com` et `api.github.com`, en plus du SFTP réel. L’écoute HTTP reste en boucle locale et les restrictions d’accès Nginx/LAN restent applicables. Le service fourni dans ce dépôt tient compte de ce besoin. Le script central refuse la livraison si `IPAddressDeny` reste défini ou si aucune des deux méthodes de connexion n’est configurée ; `DRIVE_ENV_FILE` dans Pad-Suite doit correspondre à l’`EnvironmentFile` réel.

Le build existant (`bash scripts/build-web.sh`, puis `cargo build --locked --release -p glassftp-server`) embarque la navigation et la connexion. Pas de nouvelle migration manuelle : les informations d’auteur utilisent la base SQLite existante. Sauvegarder `DATABASE_PATH` avec ses fichiers WAL en arrêtant le service (ou avec une sauvegarde SQLite cohérente), les fichiers SFTP et la configuration. Les sessions restent en mémoire, huit heures maximum ; tout redémarrage demande une nouvelle connexion.

Après redémarrage, la sonde `/health` avec le bon `Host` reste publique. Vérifier également connexion GitHub, import, édition texte, déplacement, corbeille/restauration, auteurs dans le panneau Détails et déconnexion. Une ancienne version rétablit l’accès anonyme : conserver le réseau restreint pendant un retour arrière. Ne pas supprimer la base de métadonnées lors d’une restauration des binaires.

Validation locale du 7 décembre 2026 pour cette évolution : cargo check --workspace, tests Rust (8 réussis ; fixture serveur ignorée hors intégration), 9 tests de transferts JavaScript, build WebAssembly et 33 contrôles HTTP → Rust → SSH/SFTP réussis. Recette Chrome de la navigation et du panneau Détails à 1440/390 px. Session GitHub injectée uniquement dans le binaire de tests ; aucune autorisation GitHub réelle ni compilation Linux de production effectuée.

### Validation du menu et du décor de décembre — 8 décembre 2026

Compilation Rust/WebAssembly release et génération des assets avec bash scripts/build-web.sh réussies ; wasm-bindgen-cli 0.2.130 installé temporairement depuis le cache local. Aucun test SFTP ni build Linux de production relancé.

Recette Chrome commune avec API simulées : navigation bureau/mobile (1440, 780 et
390 px), clair/sombre et persistance, clavier, sélecteur inter-applications,
activation en décembre et retrait en janvier. Les captures ont été inspectées ;
le mode réduit Todo est également couvert. Le lien public PadDrive utilise
`https://file-viewer.team-dev.local`. Aucune nouvelle configuration ni migration.
Cette validation locale ne remplace pas une recette OAuth/API/stockage sur le serveur.
Plan central : `releases/2026-12-08-menus-noel.json`, niveau `minor`. Aucun déploiement
exécuté dans cette intervention.

### Thème Noël renforcé et neige — 8 décembre 2026

Compilation Rust/WebAssembly release et génération des assets réussies via bash scripts/build-web.sh avec wasm-bindgen-cli 0.2.130. Aucun build Linux ni contrôle SFTP relancé.

Recette Chrome locale avec API simulées sur les quatre apps : bureau/mobile,
clair/sombre, menus, neige en mouvement, pause persistante, respect des mouvements
réduits et disparition hors décembre. Captures inspectées. Trois tests centraux de
navigation réussis. Pas de nouvelle configuration serveur, migration ou dépendance ;
les ressources décoratives sont embarquées dans les fichiers de navigation existants.
Aucun contrôle OAuth/PostgreSQL/SFTP de production effectué. Plan central
`releases/2026-12-08-noel-neige.json`, niveau `minor` ; aucun déploiement lancé.

### Validation locale de la connexion unique

Le 16 décembre 2026, compilation Rust de développement et WebAssembly, 10 tests Rust (fixture ignorée hors intégration), 9 tests JavaScript et 43 contrôles HTTP/SFTP réussis. Parcours avec PadHub local et GitHub simulé sur Chromium bureau et mobile et WebKit mobile. Vérification du retour au lien, de la reprise silencieuse et de la déconnexion commune. Aucun contrôle GitHub réel, build Debian ou déploiement.
