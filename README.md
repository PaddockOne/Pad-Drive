# Pad-Drive

[Déployer l’application : guide rapide](DEPLOYMENT.md)

Explorateur SFTP partagé en Rust, pour un réseau local. Interface Leptos/WebAssembly, API Axum et accès aux fichiers par SSH/SFTP. Les membres de l’équipe se connectent avec leur compte GitHub.

Les essais locaux utilisent un serveur SSH/SFTP de test Paramiko. Un aller-retour de 2 Gio avec comparaison SHA-256 et cinq clients simultanés ont été vérifiés. Voir [l’état détaillé et les mesures](docs/STATUS.md).

## Télécharger plusieurs fichiers

Dans l’explorateur, utilisez **Ctrl/⌘ + clic** ou activez **Sélection multiple**. Une fois au moins deux fichiers sélectionnés, le bouton **Télécharger … fichiers (ZIP)** apparaît. L’archive `PadDrive.zip` contient les fichiers sélectionnés et leur arborescence sous `PadDrive/`, jusqu’à 200 fichiers par téléchargement.

## Démarrer

Pour **compiler sur macOS et déployer sur Debian x86_64**, lancer `bash scripts/build-debian.sh` avec Docker Desktop démarré. Le serveur Linux et l’interface sont exportés dans `target/debian-x86_64/`. Voir le [parcours Mac → Debian](docs/DEPLOYMENT.md#compiler-sur-macos-et-déployer-sur-debian-x86_64). Une compilation Cargo native sur Mac produit un binaire macOS impropre à ce déploiement.

Prérequis : Rust stable ≥ 1.92, cible `wasm32-unknown-unknown`, compilateur C, `wasm-bindgen-cli` correspondant au `Cargo.lock`, serveur OpenSSH avec extensions `fsync@openssh.com` et `posix-rename@openssh.com` pour l’éditeur.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.130 --locked --root .tools
bash scripts/build-web.sh
cargo build --locked --release -p glassftp-server
```

Configurer les variables de [.env.example](.env.example). L’application ne charge pas automatiquement un fichier `.env`. En développement, exporter les variables explicitement ou utiliser un lanceur qui charge un fichier de confiance. Les mots de passe ne doivent pas figurer dans une commande conservée dans l’historique.

Pour une connexion réelle, fournir `SFTP_USERNAME`, `SFTP_PASSWORD_FILE`, `SFTP_ROOT` et l’empreinte vérifiée `SFTP_HOST_KEY_SHA256`. Définir `APP_BASE_URL=http://127.0.0.1:8080`, `ASSET_DIRECTORY=dist` et un `DATABASE_PATH` accessible, puis lancer `target/release/glassftp-server`. Le démarrage échoue si la connexion SFTP ou sa sécurité ne peut pas être validée. Il n’existe pas de mode de données fictives.

## Tester sans votre serveur

Les tests de la file d’imports (purge, annulation et courses réseau simulées) utilisent Node.js ≥ 20, sans dépendance supplémentaire : `node --test tests/transfers.test.mjs`.

```sh
cargo test --locked
cargo build --locked -p glassftp-server
bash scripts/build-web.sh
python3 -m venv .tools/venv
.tools/venv/bin/pip install paramiko==4.0.0
.tools/venv/bin/python tests/integration.py
# Ajoutez --large pour tester un aller-retour de 2 Gio et mesurer le RSS.
# Prévoir au moins 3 Gio d’espace temporaire libre pour cet essai.
# Ajoutez --serve pour conserver temporairement l’interface de test sur :18080.
```

Les données de test sont créées dans un répertoire temporaire, les identifiants sont générés aléatoirement, les deux serveurs écoutent sur loopback. Ctrl+C arrête les serveurs et nettoie les données. Ne pas utiliser cette fixture en production.

## Repères

![Interface réelle pendant la recette SFTP locale](docs/preview.jpg)

- [Installation Debian 13](docs/DEPLOYMENT.md)
- [Architecture et choix techniques](docs/ARCHITECTURE.md)
- [API et protocole d’upload](docs/API.md)
- [Sécurité et limites de concurrence](docs/SECURITY.md)
- [Tests, fonctionnalités et suites du développement](docs/STATUS.md)

```text
crates/server    API, configuration, journal SQLite, transferts, SSE
crates/sftp      pool SSH, clé hôte épinglée, confinement et I/O SFTP
crates/shared    contrats sérialisés et chemins validés
crates/web       interface réactive Leptos
assets          CSS, icônes SVG, pont navigateur File/Blob
deploy          exemples Nginx, OpenSSH, systemd et nftables
tests           fixture SFTP et tests HTTP de bout en bout
```

Les favoris et les récents sont locaux au navigateur. Les collaborateurs autorisés partagent les fichiers, les transferts et la corbeille via le compte SFTP commun.

## Identité visuelle PAD

L’interface reprend le design classique de **pad-stockage** (`src/admin/plein-quai.css`) : palette bleu-vert, navigation latérale, DM Sans et titres Barlow Condensed, en clair et en sombre.

Les valeurs communes sont dans [`assets/pad-theme.css`](assets/pad-theme.css). Garder cette base identique dans Pad-Drive, Pad-Ticket et PadTodo ; les styles propres à chaque outil restent dans sa feuille principale. Les polices et leurs licences sont embarquées dans [`assets/fonts/`](assets/fonts/), sans requête vers un service de polices externe.

Le logo de **Pad-Drive** représente Bernard coiffé d’une baie de stockage. Le sélecteur d’applications donne accès à l’atelier PadBernard. Sa source est [`assets/logo.svg`](assets/logo.svg) ; le favicon [`assets/favicon.svg`](assets/favicon.svg) reprend exactement le même dessin. Le symbole doit rester distinct de ceux des autres applications, y compris en monochrome et en navigation compacte.

Pour ajouter une icône fonctionnelle, utiliser le composant Leptos `Icon` avec les formes de `lucide-static` 1.89.0. Les formes sont intégrées à WebAssembly et la licence est copiée dans le dossier publié. Donner un libellé accessible à chaque bouton sans texte. [Catalogue Lucide](https://lucide.dev/icons/) · [Composant et formes SVG](crates/web/src/icons.rs) · [Licence](assets/lucide-license.txt)

## Navigation Pad Suite

Le bouton **Tutoriel** (livre ouvert), à côté d’**Applications**, présente l’import, le filtre et la création d’un ZIP. Testez vos connaissances sans envoyer ni télécharger de fichier. Sur la page de connexion, le parcours est limité à la connexion et à la navigation.

Utilisez **Précédent** et **Suivant** ou les flèches gauche et droite. Appuyez sur **Échap** ou cliquez ailleurs pour quitter. Un clic hors d’un aperçu propose de confirmer l’abandon d’un texte modifié. Les dialogues de création et de renommage restent ouverts si le nom a changé.

Dans la navigation, **Retour à PadHub** ouvre directement l’accueil du hub. Le menu **Applications** regroupe les quinze applications de la suite, jeux compris. **PadReview** ouvre son installation dans PadTamagotchi. Pour partager une note chiffrée à lecture unique, choisir [PadSecret](https://secret.team-dev.local) (port 8098 en local). Le fil d’Ariane commence par l’application, permet de revenir aux parents et marque la page courante. Sur mobile, la navigation s’ouvre en panneau.

Les fichiers `pad-navigation.js`, `pad-navigation.css`, `pad-switcher.css`, `pad-suite-links.json`, `lucide-license.txt` et `suite-logos/` sont embarqués dans chaque application, sans appel au serveur PadHub. Leur référence est `Pad-Suite/assets/navigation/`. Modifier les adresses publiques et `localUrl` dans `assets/pad-suite-links.json`, puis recompiler si nécessaire ; ne pas modifier seulement les fichiers générés. Le retour utilise l’adresse de PadHub, avec le port 4100 en local.

## Connexion GitHub et traçabilité

Si la [connexion unique PadHub](DEPLOYMENT.md#connexion-unique-avec-padhub) est activée, ouvrez PadDrive dans le même navigateur que les autres applications. Votre session PadHub est reprise automatiquement. À la première visite, choisissez **Se connecter avec PadHub** et autorisez GitHub. **Se déconnecter de la Pad Suite** ferme cette session dans toutes les applications reliées. Sauvegardez vos modifications avant de confirmer.

Dans ce mode, PadDrive demande au hub de valider la session à chaque requête privée. Il reçoit un identifiant opaque et l’identité GitHub côté serveur. Le jeton GitHub reste dans le hub. Une panne du hub bloque les nouvelles requêtes privées. Après redémarrage de PadDrive, rechargez la page pour reprendre la session PadHub encore active.

En mode autonome, sans configuration PadHub, choisissez **Se connecter avec GitHub**. L’accès aux données exige une connexion via une **GitHub App**, comme PadTicket. La GitHub App doit être installée sur le dépôt privé **PaddockOne/Paddock-one**, avec la permission de lecture des métadonnées du dépôt. L’utilisateur doit lui-même avoir accès à ce dépôt. Aucun scope OAuth global `repo` n’est demandé. Chaque application conserve ses propres cookies.

Dans les deux modes, le serveur utilise le flux d’autorisation avec `state` à usage unique et PKCE S256. Les cookies propres à chaque application sont HttpOnly, SameSite=Lax, Secure en HTTPS. Les sessions locales restent uniquement en mémoire, huit heures au maximum (ou jusqu’à l’expiration du jeton). Un redémarrage les supprime ; utiliser **une seule instance du serveur**. La permission est revérifiée au plus tard après 60 secondes à la requête suivante. Les flux SSE sont renouvelés chaque minute ; un téléchargement déjà commencé peut se terminer après une révocation. Les sondes de santé restent publiques.

Les auteurs et leurs identifiants GitHub sont déterminés par le serveur. Les espaces restent partagés entre les collaborateurs autorisés. Les données antérieures sans auteur restent affichées comme « Auteur inconnu » ; aucun auteur historique n’est inventé.

Référence : [flux d’autorisation GitHub App et PKCE](https://docs.github.com/en/apps/creating-github-apps/authenticating-with-a-github-app/generating-a-user-access-token-for-a-github-app).

L’inspecteur des fichiers et dossiers affiche la création et la dernière modification attribuables à PadDrive. Les métadonnées sont enregistrées dans la base SQLite existante (`DATABASE_PATH`), distincte des fichiers SFTP. Elles suivent renommages, déplacements de dossiers, corbeille et restauration ; une copie ou un import reçoit une nouvelle création. Une modification extérieure détectée par la révision SFTP masque l’attribution : le serveur SFTP n’expose pas l’identité GitHub de ses utilisateurs. La révision repose sur taille, date et permissions ; deux modifications extérieures indistinguables dans cette révision ne peuvent pas être détectées. Une panne entre écriture SFTP et journal SQLite peut laisser l’attribution indisponible : les deux stockages ne forment pas une transaction distribuée.

`tests/integration.py` compile et lance exclusivement le binaire de tests Rust avec un PadHub simulé pour le parcours SSO, puis une session en mémoire initialisée sous `#[cfg(test)]`. Le binaire de production ne possède aucun contournement d’authentification. La fixture SSH/SFTP et les données restent temporaires ; elle ne valide pas une autorisation réelle sur GitHub.

### Navigation commune et touches de Noël

Le menu latéral reprend les dimensions, le bloc Paddock-One, les états actifs et
le pied de navigation communs à PadHub, PadTodo, PadDrive et PadTicket. Le sélecteur
ouvre PadDrive sur `https://file-viewer.team-dev.local` (port 8080 en développement
local). Les fichiers `pad-navigation.*`, `pad-switcher.css`, `pad-suite-links.json`
et les logos sont embarqués dans cette application, sans dépendance au serveur du hub.

En décembre, les thèmes clair et sombre prennent les couleurs de Noël : crème et
vert sapin, guirlandes rouges/dorées, bandeau avec sapins et cadeaux, flocons qui
tombent. La neige laisse passer les clics ; le bouton du bandeau permet de la mettre
en pause et conserve ce choix localement. Elle est désactivée automatiquement avec
la préférence système de mouvements réduits. Décorations et neige disparaissent
hors décembre. Les préférences d’apparence restent conservées ; les jeux ne sont
pas modifiés. La navigation mobile utilise un tiroir à partir de 800 px et moins.
