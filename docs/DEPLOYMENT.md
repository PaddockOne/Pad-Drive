# Installation sur Debian 13

Cette procédure est fournie pour une machine Debian dédiée ou un serveur dont l’administrateur adapte les comptes, les chemins, le DNS et les restrictions réseau. Les exemples ne sont pas appliqués automatiquement. La qualification réelle sur Debian reste obligatoire avant usage quotidien.

## 1. Préparer et compiler

Installer les mises à jour de sécurité puis les outils de compilation :

```sh
sudo apt update
sudo apt install build-essential pkg-config ca-certificates curl git openssh-server nginx sqlite3 nftables
```

Installer Rust stable ≥ 1.92 avec la méthode officielle de votre organisation. Les commandes de cette section compilent directement sur Debian pour l’architecture du serveur. Pour conserver un build depuis le Mac, utiliser le [parcours Docker ci-dessous](#compiler-sur-macos-et-déployer-sur-debian-x86_64). Un binaire compilé nativement pour macOS n’est pas déployable sur Linux. Prévoir environ 8 à 10 Go libres pour les dépendances et les builds.

```sh
rustup target add wasm32-unknown-unknown
cargo fetch --locked
cargo install wasm-bindgen-cli --version 0.2.130 --locked --root .tools
cargo test --locked
bash scripts/build-web.sh
cargo build --locked --release -p glassftp-server
```

La résolution est verrouillée dans Cargo.lock. Pour une compilation hors ligne, préparer auparavant le toolchain, les dépendances (`cargo vendor` si nécessaire) et wasm-bindgen. L’exécution de l’application ne nécessite aucun accès Internet.

**Où sont les fichiers à installer après un build natif sur Debian ?** Depuis la racine du dépôt, `cargo build --locked --release -p glassftp-server` produit le fichier exécutable **`target/release/glassftp-server`** (sans extension), à copier vers `/opt/glassftp/bin/glassftp-server`. `bash scripts/build-web.sh` produit séparément le dossier **`dist/`**, dont tout le contenu va dans `/opt/glassftp/dist/`. Ces résultats de compilation sont ignorés par Git : ils n’apparaissent pas après un simple téléchargement ou clonage des sources. Le script web seul ne génère pas le binaire serveur.

### Compiler sur macOS et déployer sur Debian x86_64

Ce parcours construit le serveur **Linux x86_64** et l’interface WebAssembly depuis le Mac, avec Docker Desktop démarré. Le serveur de destination n’a besoin ni de Docker ni de Rust. Le Dockerfile utilise l’image officielle `rust:1-bookworm` (Debian 12) pour une cible Debian 12/13, et le script impose `linux/amd64`, y compris sur un Mac Apple Silicon. Le premier build télécharge les outils et peut être long sous émulation. La version Rust suit le tag `1-bookworm` ; les dépendances applicatives restent verrouillées par `Cargo.lock`.

**Sur le Mac**, depuis la racine du dépôt :

```sh
bash scripts/build-debian.sh
file target/debian-x86_64/bin/glassftp-server
```

Attendre le message de réussite. `file` doit afficher **`ELF 64-bit … x86-64`**, jamais `Mach-O`. Les deux éléments à déployer sont dans le même dossier :

```text
target/debian-x86_64/
├── bin/glassftp-server    → /opt/glassftp/bin/glassftp-server
└── dist/                 → /opt/glassftp/dist/
```

Transférer ce dossier vers le répertoire personnel du compte d’administration, en adaptant `team_dev@servdev` si nécessaire :

```sh
scp -r target/debian-x86_64 team_dev@servdev:~/
```

**Sur Debian**, pour mettre à jour une installation existante : sauvegarder les données selon la section [Sauvegarder, restaurer et mettre à jour](#sauvegarder-restaurer-et-mettre-à-jour), puis exécuter les commandes dans l’ordre. Si une commande échoue, corriger l’erreur avant de poursuivre.

```sh
cd ~/debian-x86_64
file bin/glassftp-server
uname -m
# Attendu : ELF x86-64 pour le fichier, x86_64 pour le serveur.
sudo systemctl stop glassftp
sudo cp -a /opt/glassftp "/opt/glassftp-backup-$(date +%Y%m%d-%H%M%S)"
sudo install -o root -g root -m 0755 bin/glassftp-server /opt/glassftp/bin/glassftp-server
sudo cp -r dist/. /opt/glassftp/dist/
sudo chown -R root:root /opt/glassftp/dist
sudo systemctl reset-failed glassftp
sudo systemctl start glassftp
sudo systemctl status glassftp --no-pager -l
sudo journalctl -u glassftp --since "5 minutes ago" --no-pager
```

`install -m 0755` donne au fichier les permissions d’exécution nécessaires ; une simple copie peut les perdre. Vérifier ensuite `/health` via le domaine HTTPS configuré et refaire un import/téléchargement. En cas d’échec, arrêter le service et réinstaller ensemble `bin/glassftp-server` et `dist/` depuis une sauvegarde fonctionnelle. Une sauvegarde du binaire macOS déjà défectueux ne permet pas de rétablir le service.

Pour une première installation, utiliser ces mêmes fichiers après la création des comptes et répertoires de la section 2, puis poursuivre la configuration des sections suivantes. Les chemins source de cette section deviennent `~/debian-x86_64/bin/glassftp-server` et `~/debian-x86_64/dist/`.

**Validation :** build complet exécuté depuis macOS avec Docker Desktop ; binaire exporté confirmé `ELF 64-bit x86-64`, mode 0755, avec l’interface dans `dist/`. Son chargement a été vérifié dans des conteneurs Debian 12 et Debian 13 sans réseau : il atteint le contrôle de configuration et rejette volontairement `APP_HOST=0.0.0.0`. Ce contrôle confirme le format, l’architecture et le chargement des bibliothèques, pas le fonctionnement SFTP/Nginx en production ; effectuer la recette de la section 8 après installation.

Références : [builds Docker multiplateformes](https://docs.docker.com/build/building/multi-platform/), [export de binaires](https://docs.docker.com/build/building/export/), [image officielle Rust](https://hub.docker.com/_/rust).

## 2. Séparer les comptes et répertoires

```sh
sudo useradd --system --user-group --home-dir /var/lib/glassftp --shell /usr/sbin/nologin glassftp
sudo useradd --system --user-group --home-dir /shared --shell /usr/sbin/nologin glassftp-sftp
sudo passwd glassftp-sftp
sudo install -d -o root -g root -m 0755 /srv/glassftp
sudo install -d -o glassftp-sftp -g glassftp-sftp -m 0750 /srv/glassftp/shared
sudo install -d -o root -g root -m 0755 /opt/glassftp/bin /opt/glassftp/dist
sudo install -d -o glassftp -g glassftp -m 0700 /var/lib/glassftp
sudo install -d -o root -g glassftp -m 0750 /etc/glassftp
sudo install -o root -g root -m 0755 target/release/glassftp-server /opt/glassftp/bin/glassftp-server
sudo cp -r dist/. /opt/glassftp/dist/
sudo chown -R root:root /opt/glassftp
```

Choisir un mot de passe unique via l’invite `passwd`, jamais dans une commande passée en argument ou dans Git. Le compte HTTP `glassftp` ne doit pas appartenir au groupe `glassftp-sftp`. Tous les parents du chroot doivent appartenir à root sans écriture de groupe/autres. La racine SFTP applicative est `/shared`, distincte du chemin Debian `/srv/glassftp/shared`.

## 3. Configurer OpenSSH

Adapter puis installer `deploy/openssh/glassftp.conf` dans `/etc/ssh/sshd_config.d/70-glassftp.conf`. Vérifier que le service principal inclut bien ce répertoire. Le compte partagé est limité à internal-sftp, sans shell, forwarding ni connexion depuis le LAN. L’administration SSH existante reste séparée.

```sh
sudo install -d -m 0755 /etc/ssh/sshd_config.d
sudo install -o root -g root -m 0644 deploy/openssh/glassftp.conf /etc/ssh/sshd_config.d/70-glassftp.conf
sudo /usr/sbin/sshd -t
sudo /usr/sbin/sshd -T -C user=glassftp-sftp,host=localhost,addr=127.0.0.1 | grep -E '^(chrootdirectory|forcecommand) '
```

La configuration effective doit afficher ces deux valeurs (l’ordre peut varier) :

```text
chrootdirectory /srv/glassftp
forcecommand internal-sftp -d /shared -u 0027
```

Si elle affiche `none`, le fichier n’est pas pris en compte ou une autre règle correspondante prend priorité. Vérifier l’inclusion de `/etc/ssh/sshd_config.d/*.conf` dans la section globale de `/etc/ssh/sshd_config` et les autres règles `Match` avant de recharger. Avec ce chroot, `/shared` dans SFTP désigne `/srv/glassftp/shared` sur Debian. Un `ls /shared` exécuté au prompt Linux ne vérifie pas le répertoire partagé du chroot. Le compte à shell `nologin` doit utiliser `internal-sftp` comme prévu.

Après validation des deux valeurs et succès de `sshd -t` :

```sh
sudo systemctl reload ssh
sudo ssh-keygen -lf /etc/ssh/ssh_host_ed25519_key.pub -E sha256
```

Garder la session SSH d’administration ouverte et tester une deuxième session avant de se déconnecter. Copier l’empreinte obtenue **directement sur le serveur** dans `SFTP_HOST_KEY_SHA256`. Ne pas approuver aveuglément une clé obtenue par le réseau. Si plusieurs algorithmes de clé hôte sont proposés, vérifier que le client négocie bien la clé épinglée ; utiliser la clé Ed25519 de préférence. La rotation des clés exige une mise à jour explicite de la configuration et un redémarrage de Pad-Drive.

Les répertoires `.glassftp/uploads` et `.glassftp/trash` sont créés via SFTP au premier démarrage avec mode 0700. Ils doivent rester sur le même filesystem que les fichiers partagés. Ne pas y placer de montage distinct. Les symlinks ne sont pas utilisables depuis l’application.

## 4. Configuration et secrets

Installer `.env.example` comme `/etc/glassftp/glassftp.env`, mode 0640, propriétaire root:glassftp. Remplacer le DNS, la racine, l’empreinte et les paramètres adaptés. Enregistrer le mot de passe via un éditeur administrateur dans `/etc/glassftp/sftp-password`, également root:glassftp et 0640. Le fichier doit contenir uniquement le mot de passe. Ne pas stocker une deuxième copie dans `.env` ou les logs.

```sh
sudo chown root:glassftp /etc/glassftp/glassftp.env /etc/glassftp/sftp-password
sudo chmod 0640 /etc/glassftp/glassftp.env /etc/glassftp/sftp-password
```

`APP_BASE_URL` doit correspondre exactement à l’origine utilisée par les navigateurs, par exemple `https://glassftp.lan`. Pas de sous-chemin. Le backend refuse une écoute non loopback et un nom d’hôte HTTP inattendu.

## 5. systemd

```sh
sudo install -m 0644 deploy/systemd/glassftp.service /etc/systemd/system/glassftp.service
sudo systemctl daemon-reload
sudo systemctl enable --now glassftp
sudo systemctl status glassftp
sudo journalctl -u glassftp -n 50 --no-pager
```

Le service n’a accès en écriture qu’à son état SQLite, et aucun accès direct à `/srv/glassftp`. Le service doit joindre son serveur SFTP et, pour l’authentification, PadHub ou GitHub selon le mode choisi ; l’ancienne restriction IPAddressDeny est à retirer selon la section de mise à jour ci-dessous.

## 6. HTTPS et Nginx

Créer un enregistrement DNS interne `glassftp.lan` pointant sur l’IP LAN du serveur. Utiliser votre autorité de certification interne pour un certificat comportant ce nom dans le SAN. Installer la chaîne et la clé dans `/etc/glassftp/tls/` (clé lisible par root uniquement). Distribuer le certificat **de l’autorité** dans le magasin de confiance système de chaque poste ; vérifier les procédures propres à Firefox si celui-ci n’utilise pas le magasin système. Ne pas demander aux collègues de contourner une alerte de certificat.

Adapter `deploy/nginx/glassftp.conf`, en particulier le sous-réseau `192.168.10.0/24`, le hostname et les certificats. Installer le fichier dans `/etc/nginx/conf.d/`, puis :

```sh
sudo nginx -t
sudo systemctl reload nginx
```

Le buffering est désactivé dans les deux directions. La limite de 8 Mio concerne chaque fragment HTTP, et permet des fichiers de plusieurs Go. Les délais mesurent une période sans activité ; ils ne limitent pas la durée totale d’un transfert qui progresse. Le heartbeat SSE maintient les connexions ouvertes. Les assets sont servis localement ; cette version choisit `no-store` pour éviter les mélanges de versions JS/WASM. Un cache avec noms d’assets empreintés pourra être ajouté ultérieurement.

Nginx doit être l’unique entrée LAN. Ne pas ajouter de CORS générique. Adapter les serveurs par défaut pour rejeter les noms inconnus sans perturber les autres sites de la machine.

## 7. Pare-feu

`deploy/nftables.example.nft` est un **exemple à fusionner**, pas un script à exécuter tel quel. Il n’ouvre HTTPS qu’au LAN prévu, SSH à l’administration, conserve loopback et les connexions établies, et bloque le reste. Il ne contient pas `flush ruleset`. Prévoir les autres services, le port SSH réel et IPv6 ; aucune plage IPv6 LAN n’est autorisée par défaut.

Faire valider le fichier avec `nft -c -f fichier-adapte.nft`, garder une console de secours, prévoir un retour arrière temporisé selon vos procédures et vérifier l’accès SSH depuis une deuxième session avant de rendre les règles persistantes. Aucun changement de pare-feu n’a été effectué pendant ce développement.

## 8. Recette avant ouverture à l’équipe

- Vérifier `ss -ltnp` : Pad-Drive uniquement sur 127.0.0.1:8080 ; aucun port de fixture.
- Tester HTTPS depuis un poste LAN autorisé et le refus depuis un réseau non autorisé.
- Vérifier le refus d’une mauvaise empreinte SSH, puis restaurer la configuration correcte.
- Exécuter les cas de `docs/STATUS.md` contre votre OpenSSH, dans une racine de recette jetable.
- Faire upload/download d’un fichier de plusieurs Go et comparer SHA-256 ; surveiller RSS, espace disque et débit réel.
- Lancer cinq sessions avec transferts concurrents, interrompre le réseau puis redémarrer le backend.
- Tester les conflits d’édition, la corbeille, la restauration et une sauvegarde complète.

La fixture automatisée valide le protocole, mais ne remplace pas cette recette Debian/Nginx/OpenSSH.

## Sauvegarder, restaurer et mettre à jour

La corbeille n’est pas une sauvegarde. Sauvegarder ensemble les fichiers SFTP (y compris `.glassftp/trash`), les métadonnées SQLite, la configuration et les secrets dans un stockage chiffré soumis à contrôle d’accès. Pour une sauvegarde cohérente simple, arrêter Pad-Drive et suspendre les clients SFTP externes le temps d’un snapshot filesystem. Pour une sauvegarde SQLite à chaud, utiliser l’API backup ou `sqlite3 ... '.backup ...'`, jamais copier uniquement le `.sqlite` en ignorant son WAL.

Pour une mise à jour, suivre les [commandes de compilation et de remplacement du guide rapide](../DEPLOYMENT.md#5-mettre-à-jour-une-installation-existante). Elles s’exécutent depuis le dossier des sources de la nouvelle version, sur Debian : le binaire source est `target/release/glassftp-server`, sa destination est `/opt/glassftp/bin/glassftp-server`. Construire/tester avant d’arrêter le service, sauvegarder l’état, remplacer **ensemble** binaire et `dist`, puis redémarrer et vérifier `/health` via Nginx. Conserver la version précédente pour rollback. Le format SQLite V1 est une table de documents versionnée par le code ; aucune migration incompatible n’est fournie à ce stade.

Après une panne pendant `committing`, arrêter les écritures et comparer le journal SQLite, le temporaire UUID et la destination. Ne jamais supprimer une destination sur la seule base de sa taille. Si le renommage a eu lieu, conserver le fichier final et réconcilier le journal après vérification du contenu ; si le temporaire existe encore, conserver les deux jusqu’à résolution. Les orphelins issus de copie/édition interrompue peuvent nécessiter un nettoyage administrateur dans `.glassftp/uploads`. Ne pas supprimer automatiquement tout le répertoire.

## Mise à jour de la connexion GitHub

Pour utiliser la connexion unique, suivre la [configuration de PadHub](../DEPLOYMENT.md#connexion-unique-avec-padhub). Les étapes suivantes concernent le mode autonome.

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
