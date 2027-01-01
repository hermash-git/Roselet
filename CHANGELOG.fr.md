[English](CHANGELOG.md) · **Français**

# Journal des versions

Format inspiré de [Keep a Changelog](https://keepachangelog.com/fr/1.1.0/), versions selon [SemVer](https://semver.org/lang/fr/).

## [Non publié]

### Ajouté

- **Mots de passe et clés SSH d’un coffre Bitwarden ou Vaultwarden** (Réglages › Vaultwarden / Bitwarden) : choisissez un élément du coffre dans un hôte ou un dossier, et Roselet le lit à la connexion, pour les sessions, le SFTP, les tunnels et les rebonds. Lecture seule, par l’outil officiel `bw` de Bitwarden, à installer et à connecter une fois. Rien n’est copié dans le trousseau. Les versions d’avant ne peuvent pas ouvrir une liste d’hôtes qui s’en sert : mettez d’abord à jour toutes vos machines synchronisées.
- **Boutons « précédent » et « suivant » de la souris** : ils parcourent les pages, onglets et sections de réglages visités, comme dans un navigateur. Alt+← et Alt+→ font pareil hors d’un terminal. Ils ne ferment jamais rien, et n’agissent pas tant qu’une fenêtre ou un formulaire est ouvert.
- **API des plugins 0.6** (0.1 à 0.5 toujours acceptées) : un plugin peut dire qu’il a une page précédente ou suivante, et les mêmes boutons parcourent alors d’abord ses pages.

## [0.6.0] — 2027-01-01

### Ajouté

- **Export et import chiffrés** (Réglages › Import et export) : un fichier `.roselet` protégé par un mot de passe, avec les hôtes, dossiers, snippets, tunnels, clés de serveur approuvées et réglages, à ouvrir sur une autre machine. Les secrets du trousseau n’y sont ajoutés que si vous le demandez et retapez le mot de passe maître. L’import montre d’abord ce qui va changer, ne supprime jamais rien et garde une copie de la liste d’avant.
- **Clés SSH dans le trousseau** (page Trousseau) : rangez une clé une fois, choisissez-la dans plusieurs hôtes ou dossiers, et emportez-la dans un export avec les secrets. Le fichier de clé n’est pas modifié. Dès qu’une clé est rangée, les versions d’avant refusent d’ouvrir le trousseau : elles ne peuvent donc pas la perdre.
- **Synchronisation entre vos machines, expérimentale** (Réglages › Synchronisation), par votre propre serveur [roselet-sync](https://github.com/hermash-git/roselet-sync), qui ne garde qu’un fichier chiffré qu’il ne peut pas lire. Hôtes, dossiers, snippets, tunnels, réglages, secrets et clés SSH rangées suivent tout seuls, trousseau ouvert. Si deux machines changent la même chose, l’autre valeur est mise de côté et peut être reprise ; les 20 dernières versions peuvent être rétablies. Éteinte tant que vous ne donnez pas de serveur. Une fois allumée, les versions d’avant refusent d’ouvrir le trousseau.

### Corrigé

- **Le texte en gras du terminal sous Windows** était dessiné avec une police proportionnelle, ce qui laissait un écart entre l’invite et le curseur. Les polices installées sont maintenant demandées avec les épaisseurs exactes qu’elles ont ; sans gras utilisable, le texte gras s’affiche en normal.
- **Le trousseau n’est plus annoncé « endommagé » sur une machine très chargée** : la limite du coût d’ouverture est maintenant fixe, au lieu de suivre la vitesse de la machine à cet instant. Le chiffrement et les fichiers existants ne changent pas.
- **Les pages de plugin s’ouvrent en haut** : changer d’onglet, ouvrir une fiche ou une confirmation ne garde plus le défilement de la page d’avant, qui pouvait cacher la question ; revenir en arrière retrouve l’endroit quitté.

## [0.5.0] — 2026-12-27

### Ajouté

- **SSHRUST devient Roselet** : nouveau nom partout, nouveau logo, une invite dont le curseur est un roselet, lisible sans distinguer ses teintes. Au premier lancement, les hôtes, le trousseau, les clés d’hôte approuvées, les réglages et les plugins sont copiés du dossier `sshrust` vers `roselet` ; l’ancien dossier n’est pas modifié.
- **Installer Roselet remplace SSHRUST** sous Windows (l’installateur retire l’ancien programme, jamais ses données) et Debian / Ubuntu (le paquet remplace `sshrust`). Une AppImage est mise à jour sur place et garde son nom de fichier. Sous macOS, supprimez vous-même l’ancien SSHRUST du dossier Applications.
- `roselet.exe` a maintenant une icône.
- **Plugin Docker : nouvelle liste des conteneurs** (plugin 0.3.0) : conteneurs regroupés par projet compose, recherche, filtres avec leurs nombres (Tous, En marche, Arrêtés, Problèmes), santé, courbe du processeur et jauge de mémoire en direct, Shell / Journal / Redémarrer / Arrêter / Démarrer / Supprimer sur chaque ligne, et les mêmes actions sur plusieurs conteneurs cochés après confirmation.
- **API des plugins 0.5** (0.1 à 0.4 toujours acceptées) : tableaux à cellules riches et cases à cocher, onglets, champ de recherche, boutons à icône, pastilles d’état, jauges, courbes, encadrés, 28 icônes dessinées par Roselet, et une minuterie qui ne tourne que quand le plugin est affiché.
- **Fichiers compose pour les plugins** (API 0.5) : permission `docker.files` pour lire et modifier seulement les fichiers compose et le `.env` des stacks que Docker donne ; c’est Roselet qui le fait, sans jamais écraser un fichier changé sur le serveur, en retrouvant le vrai fichier d’une stack créée par un outil en conteneur (Dockhand, Portainer…), et par le sudo de Docker au besoin. Un éditeur de texte (numéros de ligne, couleurs YAML et `.env`, annulation), deux parties côte à côte, vérification compose d’un texte non enregistré, options de déploiement et sortie en direct.
- **POST suivi pour les plugins** (API 0.5) : `docker_stream` peut aussi envoyer un POST ; une image de n’importe quelle taille se télécharge avec son avancement, et s’annule.

### Modifié

- Les nouveaux journaux de session vont dans `Documents/Roselet/logs`, sauf si vous avez choisi un dossier ; ceux qui sont déjà dans `Documents/SSHRUST/logs` y restent.
- La commande s’appelle `roselet`, et les variables d’essai commencent par `ROSELET_` (les `SSHRUST_` sont encore lues).
- Un plugin fait pour une version plus récente de l’app ne bloque plus les autres : la page Plugins dit qu’il demande une version plus récente, et son autorisation est gardée.
- Les plugins exportent `roselet_api`, `roselet_alloc` et `roselet_handle` ; les anciens noms `sshrust_*` restent acceptés, donc les plugins déjà publiés continuent de marcher. Un plugin construit avec le nouveau SDK ne se charge pas dans la 0.4.2 ni avant.
- Le plugin Docker vit désormais seulement dans [son propre dépôt](https://github.com/hermash-git/sshrust-docker) ; la copie dans `plugins/docker` est retirée.

### Corrigé

- **Clés RSA** : elles étaient signées en SHA-1, que les serveurs OpenSSH refusent depuis la version 8.8 ; elles le sont maintenant en SHA-2 quand le serveur le permet. Les clés Ed25519 et ECDSA, et l’agent SSH, n’étaient pas concernés.
- Sous Linux sans portail de bureau, « Parcourir… » pour un fichier de clé ne faisait rien si `~/.ssh` n’existait pas (de même pour le dossier des journaux) : le dialogue s’ouvre maintenant dans le dossier existant le plus proche.

## [0.4.2] — 2026-12-26

### Sécurité

- Un nouvel hôte pouvait reprendre l’identifiant d’un hôte supprimé, et avec lui son accès Docker dans un plugin ou son mot de passe enregistré. Les identifiants sont désormais tirés au hasard et jamais réutilisés, et supprimer un hôte retire son accès Docker et ses secrets (au prochain déverrouillage si le trousseau est fermé). Vérifiez une fois les hôtes cochés dans le plugin Docker.

## [0.4.1] — 2026-12-25

### Ajouté

- **Plugins officiels en un clic** : la page Plugins liste les plugins officiels (Docker, Tailscale…) avec leur nom et leur description, même quand aucun n’est installé ; « Installer » ouvre la confirmation habituelle. Noms et descriptions viennent de `catalog.toml`, signé par la clé « plugins » dans la même release que la liste officielle.

### Modifié

- Un champ inconnu en tête de la liste officielle est désormais ignoré : la liste peut s’enrichir sans casser cette version.

### Corrigé

- Quand GitHub refuse une demande parce que sa limite est atteinte (60 demandes par heure depuis une adresse, sans compte), les plugins et les mises à jour le disent, avec le nombre de minutes avant de réessayer, au lieu de « le serveur a répondu 403 ».

## [0.4.0] — 2026-12-24

### Ajouté

- **Plugins** (API 0.1 à 0.4, instable) : des plugins WebAssembly copiés dans le dossier des plugins ajoutent jusqu’à deux sections sous « PLUGINS » dans la barre latérale. Bac à sable sans aucun import (ni fichiers, ni réseau, ni secrets), 64 Mio de mémoire, environ une seconde de calcul par événement, fil dédié ; ne tourne qu’une fois autorisé dans Réglages › Plugins, avec un interrupteur par permission (`hosts.read` sans aucun secret, `storage`), et à nouveau après toute modification de son fichier. Chaque page de plugin a un en-tête de SSHRUST qu’il ne peut pas masquer ; les noms des pages de SSHRUST sont réservés. Guide dans `docs/plugins.fr.md`, plugin d’exemple dans `examples/plugin-hello`, bibliothèque Rust `crates/plugin-sdk`.
- **Plugins depuis GitHub** : installation par `auteur/dépôt` depuis la dernière release du plugin ; chaque fichier signé avec minisign (la signature nomme le fichier), téléchargé en mémoire, rien d’écrit avant la carte de confirmation ; la clé de l’auteur est retenue à la première installation et une autre clé est refusée ; mises à jour vérifiées au démarrage (au plus une fois par jour) et à la demande, « Mettre à jour » redemande les permissions nouvelles, « Revenir à la version … », « Désinstaller ».
- **Plugins officiels** : liste signée de `hermash-git/sshrust-plugins` (numéro jamais en arrière, versions retirées) et clé « plugins » distincte de celle de l’app ; pastille verte « Plugin officiel », id officiels réservés.
- **Page Plugins** toujours dans la barre latérale (nombre de plugins ou de mises à jour), aussi dans la palette ; une section de plugin s’ouvre en page ou en fenêtre au-dessus de la page en cours (`display` dans le manifeste, le choix de l’utilisateur l’emporte).
- **Modèle de plugin** `templates/plugin` : plugin minimal et workflow GitHub qui le teste, le compile, le nomme, le signe et le publie.
- **Docker pour les plugins** (API 0.2 ; la 0.1 reste acceptée) : permission `docker` donnée hôte par hôte dans la carte du plugin (« accès Docker = accès root »). SSHRUST ouvre sa propre connexion SSH par hôte (clé d’hôte, secret et rebonds comme pour un onglet, seulement pendant que le plugin est affiché) et joint le socket Docker par `direct-streamlocal` ; le plugin n’envoie que des requêtes vérifiées (réponses bornées, flux de journaux regroupés et plafonnés, annulation). Rien à installer sur le serveur.
- **Plugin Docker** (officiel, `plugins/docker`) : conteneurs (en marche ou tous, démarrer, arrêter, redémarrer, statistiques, suppression en deux clics, journal en direct), images, volumes et réseaux (suppression en deux clics), hôte choisi parmi ceux cochés et retenu. Rien à installer sur le serveur.
- **Docker sans le socket** : quand le serveur refuse le socket transféré, la même API passe par `docker system dial-stdio` en SSH ; quand le démon refuse l’utilisateur, `sudo -n`, puis une fenêtre de SSHRUST « Utiliser sudo pour Docker ? » (mot de passe donné à sudo, jamais au plugin, gardé pour la connexion seulement ; un mot de passe enregistré de l’hôte en un clic).
- **Docker compose et shell dans un conteneur** (API 0.3 ; 0.1 et 0.2 toujours acceptées) : `docker_compose` avec une liste fermée d’actions (`ls`, `up -d`, `down`, `restart`, `pull` ; projet et fichiers vérifiés, chaque argument protégé par SSHRUST, sudo quand l’hôte en a besoin) et `docker_shell` : après une confirmation de SSHRUST, un onglet terminal normal lance `docker exec -it` (bash, sinon sh) dans le conteneur ; le plugin ne le voit pas. Le plugin Docker gagne un onglet Compose et un bouton « Shell ».
- **Tailscale pour les plugins** (API 0.4 ; 0.1 à 0.3 toujours acceptées) : `tailscale.read` (SSHRUST lance `tailscale status --json` sur cet ordinateur et donne des champs filtrés, jamais de clé), `hosts.propose` (une fenêtre de SSHRUST à chaque fois ; hôtes seulement ajoutés, dans le dossier du plugin, clé d’hôte confirmée à la première connexion) et une pastille à côté des sections d’un plugin dans la barre latérale.
- **Plugin Tailscale** (officiel, `plugins/tailscale`, lecture seule) : les machines de votre tailnet avec leur état, OS, adresses et tags, filtre, machines hors ligne sur demande, « Ajouter à SSHRUST », pastille « N en ligne ».
- **Terminal local** (Ctrl+Maj+N, « + Terminal local » dans la barre d’onglets, ou la palette) : un shell de cette machine dans un onglet (pseudo-terminal : openpty, ConPTY sous Windows), avec recherche, liens, sélection, volets, saisie partagée, snippets et journal si toutes les sessions sont journalisées ; ni réseau ni secret. Shell dans Réglages › Terminal › « Shell local » (vide = `$SHELL` en shell de connexion, PowerShell sous Windows) ; `exit` affiche « Session terminée » avec « Relancer » ; fermer l’onglet arrête le shell.
- **Fenêtre des snippets** (Ctrl+Maj+S) : la palette de commandes réduite aux snippets, par-dessus le terminal ; la frappe filtre, Entrée envoie le snippet dans la session affichée seulement (avec Entrée à la fin seulement si le snippet est réglé sur « exécuter »), Échap ferme, « Gérer les snippets » ouvre la page Snippets.

### Modifié

- La **barre de boutons** ne coupe plus jamais un bouton : dans un volet étroit, elle montre les boutons qui tiennent entiers, puis « ⋯ », qui ouvre la fenêtre des snippets sur les boutons de la barre (dans leur ordre, envoyés à la session de ce volet).
- Pendant un gros flot de sortie, ce qui est déjà arrivé est remis à l’interface d’un coup (jusqu’à 64 Kio) au lieu de paquet par paquet : beaucoup moins de messages pour l’interface, les mêmes octets dans le même ordre, aucune attente ajoutée.
- Un gros collage part en morceaux de 64 Kio : la session continue de lire la sortie et applique un redimensionnement ou une fermeture entre deux morceaux ; les touches tapées pendant ce temps passent après le collage, jamais au milieu.
- La **page Hôtes** s’adapte aux fenêtres étroites : les boutons passent sous le titre, le nombre de colonnes de cartes suit la largeur, une adresse longue passe à la ligne dans sa carte et la barre d’état garde sa partie droite sur une ligne.

## [0.3.0] — 2026-12-18

### Ajouté

- **Échange de clés post-quantique** : les échanges hybrides sont désormais proposés en premier, `mlkem768x25519-sha256` (ML-KEM, le défaut d’OpenSSH 10) puis `sntrup761x25519-sha512` (OpenSSH 8.5 et suivants), pour qu’un trafic enregistré aujourd’hui ne puisse pas être déchiffré plus tard par un ordinateur quantique. La barre d’état affiche l’échange négocié avec un repère « Post-quantique » ou « Non post-quantique ». Les anciens serveurs restent joignables avec un échange classique. Détails dans `docs/securite.md`.

- **Surlignage de mots-clés** (Réglages › Surlignage, et section Surlignage du formulaire d’hôte) : préréglages réseau, désactivés par défaut (avertissements, états négatifs et positifs, adresses IPv4 / IPv6 et MAC, noms d’interfaces Cisco, Junos et Linux) et règles personnelles (mot ou expression régulière, couleur du thème) pour toutes les sessions ou pour un hôte. Les règles de l’hôte passent d’abord, puis les règles personnelles, puis les préréglages. Seul l’affichage change, jamais les octets reçus du serveur.

- **Barre de boutons** : une rangée de boutons sous le terminal, un par snippet choisi pour l’hôte (section Boutons du formulaire d’hôte, 20 au plus). Un clic envoie la commande dans la session affichée seulement. Chaque hôte a sa barre ; supprimer un snippet le retire des barres. Masquable par Ctrl+Maj+B, la palette de commandes ou Réglages › Terminal.

- **Journaux de session** (Réglages › Journaux, et section Journal du formulaire d’hôte), désactivés par défaut : la sortie des sessions terminal est écrite en texte brut (sans séquences ANSI ; les corrections comme le retour arrière ou les barres de progression ne laissent que la ligne finale ; les applications plein écran sont remplacées par une ligne), pour toutes les sessions ou pour les hôtes choisis. Dossier, modèle de nom (`{host}`, `{user}`, `{date}`, `{time}`), horodatage optionnel et rotation par taille (`nom.2.log`…, rien n’est supprimé). Fichiers en `0600`, écrits par un fil dédié qui ne ralentit jamais la session (les octets que le disque n’a pas suivis sont comptés et signalés dans le journal). Une pastille « Journal » dans l’en-tête de session indique le fichier.

- **Volets côte à côte** : la page Terminal se divise en 2 à 4 volets (Ctrl+Maj+D à droite, Ctrl+Maj+E en bas, Ctrl+Maj+X ferme le volet, aussi depuis la barre d’onglets et la palette de commandes). Chaque session prend la taille de son volet et suit les séparateurs ; un clic sur un onglet l’affiche dans le volet actif, un onglet glissé sur un volet s’y affiche. Fermer un volet ne ferme jamais sa session. **Saisie partagée** (Ctrl+Maj+I ou la barre d’onglets) : chaque touche et chaque collage tapés dans le volet actif partent aussi dans les sessions connectées des autres volets, encodés pour chaque terminal ; un bandeau rouge et des cadres rouges restent visibles tant qu’elle est active, elle est toujours désactivée au lancement et s’arrête d’elle-même sous deux volets.

- **Dossiers imbriqués et réglages hérités** : le « Groupe » d’un hôte devient un **Dossier**, qui peut être imbriqué (`Client/Site/Salle`, affiché en arbre indenté sur la page Hôtes). Les réglages d’un dossier (lien « Réglages du dossier » sur le dossier) donnent des valeurs par défaut à ses hôtes et sous-dossiers : utilisateur, méthode d’authentification, rebond, couleur, boutons, règles de surlignage et journal. Un champ vide hérite du dossier parent, une valeur fixée sur l’hôte l’emporte ; les règles de surlignage s’additionnent (hôte, puis dossiers du plus proche au plus lointain, puis règles globales), et le journal est actif si l’hôte ou l’un de ses dossiers le demande. Une **couleur** par hôte ou dossier marque la carte de l’hôte et son onglet (par exemple la production en rouge). Un rebond de dossier qui créerait une boucle est refusé. Les anciens `hosts.toml` s’ouvrent sans perte ; l’ancien groupe d’import `~/.ssh/config` est renommé `SSH config`.

- **Actions à la connexion** (section Actions du formulaire d’hôte et des réglages de dossier) : une fois la session ouverte, chaque action attend un texte affiché par le serveur (mot ou expression régulière, 1 à 120 s), puis envoie une commande ou un secret, dans l’ordre (par exemple `terminal length 0`, puis `enable` et son mot de passe). Les secrets ne sont jamais écrits dans `hosts.toml` : ils viennent du trousseau, ou sont demandés dans une invite masquée (et peuvent y être enregistrés). Le texte n’est cherché que dans ce que le serveur affiche après le dernier envoi : l’écho d’une commande ne déclenche jamais l’action suivante. Un texte jamais vu à temps arrête la chaîne avec un message dans le terminal ; « Actions 1/2 » et un lien « Arrêter » s’affichent dans l’en-tête de session pendant l’exécution. Les actions repartent aussi après une reconnexion ; un hôte sans action prend celles de son dossier.

- **Telnet** (choix du protocole dans le formulaire d’hôte) pour les équipements qui ne connaissent pas SSH. Telnet n’est **pas chiffré** : une pastille rouge « Telnet · non chiffré », impossible à masquer, s’affiche dans l’en-tête de session, la barre d’état et sur la carte de l’hôte, et le formulaire avertit en rouge. Négociation minimale (taille de fenêtre, type de terminal `xterm-256color`, toute autre option refusée). Ni clé d’hôte, ni authentification SSH, ni SFTP, tunnels, rebond ou reconnexion automatique ; les secrets des actions à la connexion sont demandés à chaque fois, jamais mémorisés ni enregistrés. Détails dans `docs/securite.md`.

- **Port série** (protocole « Série » dans le formulaire d’hôte) : le nom du port remplace l’adresse (choisi parmi les ports détectés sur l’ordinateur, ou tapé : `/dev/ttyUSB0`, `COM3`), avec débit, bits de données, parité, bits d’arrêt et contrôle de flux (aucun, XON/XOFF, RTS/CTS). Une pastille neutre « Série · 9600 8N1 » montre les réglages de la ligne dans l’en-tête de session, la barre d’état et sur la carte de l’hôte. Le port est ouvert en exclusif et rendu à la fermeture de l’onglet ; erreurs claires pour un port absent, occupé ou refusé (Linux : groupe `dialout`). Ni SFTP, ni tunnels, ni rebond, ni reconnexion automatique ; les secrets d’action peuvent venir du trousseau. Nouvelle dépendance : `serialport` 4.10 (MPL-2.0), compilée sans libudev.

- **Mots de passe de serveur à la demande** (section Mots de passe du formulaire d’hôte et des réglages de dossier) : les mots de passe utilisés dans une session (`sudo`, `su`, `enable`…) sont gardés dans le trousseau et tapés au besoin, jamais sans un geste de ta part : Ctrl+Maj+P, le bouton « Mot de passe » de l’en-tête de session, la palette de commandes, ou un clic sur la barre qui propose le mot de passe de l’hôte quand une invite apparaît (`[sudo] password for…`, `Password:`, ou le texte d’invite propre à l’entrée ; barre désactivable dans Réglages › Terminal). Un mot de passe ne part que vers la session où il a été demandé, jamais vers les autres volets, sans caractère de contrôle ; trousseau verrouillé : demandé au premier envoi. Telnet : demandé à chaque fois, jamais gardé. Un hôte sans mot de passe prend ceux de son dossier.

### Modifié

- Le groupe donné aux hôtes importés de `~/.ssh/config` s’appelle maintenant `SSH config` (son ancien nom contenait un `/`, qui crée maintenant un sous-dossier).

## [0.2.1] — 2026-12-14

### Ajouté

- **Langues** : interface en français et en anglais, au choix dans Réglages › Apparence › Langue (Système / Français / English), appliquée sans redémarrer. « Système » suit la langue de l’ordinateur (anglais si ce n’est pas le français). Tous les écrans, les messages d’erreur, les unités (Mo / MB) et les nombres (8,4 / 8.4) suivent la langue. Les textes sont dans `crates/app/locales/*.ftl` (format Fluent) : une nouvelle langue s’ajoute sans toucher au code.
- **Documentation en anglais** : README, document de sécurité, spécification des écrans et journal des versions existent en anglais (qui fait foi) et en français ; captures d’écran dans les deux langues.

### Modifié

- Les erreurs du cœur SSH et du trousseau sont des types précis traduits par l’application (au lieu de phrases en français) ; les détails techniques venant du système ou du serveur restent tels quels.

## [0.2.0] — 2026-12-13

### Ajouté

- **Terminal** : souris dans vim, tmux et htop (clic, molette, glisser ; Maj+clic garde la sélection locale), recherche dans l'historique (Ctrl+Maj+F, surlignage, compteur), liens cliquables (Ctrl+clic, seulement `http(s)://` et `mailto:`).
- **Tunnels** : redirections locales (-L) et distantes (-R) enregistrées par hôte, interrupteur, état et débit en direct ; écoute sur 127.0.0.1 par défaut, 0.0.0.0 seulement sur choix explicite et signalé.
- **Rebonds (ProxyJump)** : un ou plusieurs rebonds par hôte (champ « Rebond », import de `ProxyJump` depuis `~/.ssh/config`) ; clé vérifiée et secret demandé à chaque saut ; terminal, SFTP et tunnels passent par les rebonds.
- **Snippets et palette de commandes** : commandes enregistrées envoyées dans une ou plusieurs sessions (confirmation avant un envoi multiple) ; palette (Ctrl+Maj+K partout, Ctrl+K hors terminal) avec recherche approximative.
- **SFTP** : sélection multiple (Ctrl+clic, Maj+clic), envoi et téléchargement de dossiers entiers, une seule confirmation pour tous les remplacements.
- **Mises à jour** : vérification au démarrage (au plus une fois par jour, désactivable) et dans Réglages › Mises à jour ; chaque paquet est vérifié par sa signature minisign avant l'installation. Les paquets publiés sont accompagnés d'un fichier `.minisig`.

### Modifié

- La sélection du terminal s'arrête à la fin du texte de chaque ligne, et les espaces de fin ne sont plus copiés.

### Limites connues

- Depuis la v0.1.0, la mise à jour vers la v0.2.0 se fait à la main une fois (la v0.1.0 ne sait pas vérifier les mises à jour) ; les suivantes seront proposées dans l'application.
- Paquet `.deb` : l'application le télécharge et le vérifie, l'installation se lance ensuite avec la commande affichée (droits administrateur).
- Tests de bout en bout faits contre OpenSSH 9.2 ; rebonds testés avec un seul serveur qui se rejoint lui-même.
- Le DMG macOS n'est toujours pas signé (clic droit › Ouvrir au premier lancement).

## [0.1.0] — 2026-12-08

Première version publique : client SSH desktop 100 % Rust (iced, alacritty_terminal, russh), pour Linux, Windows et macOS.

### Ajouté

- **Hôtes** : cartes groupées avec étiquettes colorées, recherche, filtre « En ligne », formulaire en modale (général, authentification, clé du serveur), menu contextuel (se connecter, SFTP, modifier, dupliquer, supprimer), import de `~/.ssh/config`.
- **Authentification** : mot de passe, clé privée avec passphrase, agent SSH (`SSH_AUTH_SOCK` ; sous Windows aussi le service « OpenSSH Authentication Agent » et Pageant).
- **Terminal** : onglets multiples, vim / htop / tmux, 256 couleurs et vraies couleurs, historique, sélection à la souris, copier-coller sûr (*bracketed paste* nettoyé), forme du curseur réglable, barre d'état (algorithmes négociés, taille).
- **Sécurité** : clé du serveur vérifiée à chaque connexion (confirmation la première fois, connexion **bloquée** si elle change, empreintes enregistrée et reçue affichées, remplacement seulement en retapant le nom de l'hôte) ; `~/.ssh/known_hosts` lu sans jamais être modifié ; trousseau chiffré facultatif (age + scrypt) derrière un mot de passe maître, verrouillage automatique et Ctrl+Maj+L. Détails : [docs/securite.md](docs/securite.md).
- **Fiabilité** : coupure détectée en ~45 s (keepalive), bandeau « Reconnecter », reconnexion automatique (3 essais) quand aucun secret n'est à redemander.
- **SFTP** : deux volets (taille, date, droits), envoi et téléchargement avec progression, débit, temps restant, annulation et historique des transferts.
- **Réglages** : thème sombre / clair, police du terminal (embarquée ou installée), taille, curseur, aperçu en direct, délai de verrouillage, changement du mot de passe maître.
- **Paquets** : AppImage, `.deb` et PKGBUILD (Linux), installeur NSIS (Windows), DMG (macOS Apple Silicon), construits par GitHub Actions.

### Limites connues

- Le DMG macOS n'est pas signé : clic droit › Ouvrir au premier lancement. Pas de paquet pour les Mac Intel.
- L'installeur macOS et l'agent SSH sous Windows n'ont pas encore été essayés sur une vraie machine (le code est compilé et testé par la CI sur les trois systèmes).
- Hors v1 : tunnels, snippets, bastion en chaîne, palette de commandes, souris dans vim/tmux, recherche dans le terminal.

[0.3.0]: https://github.com/hermash-git/Roselet/releases/tag/v0.3.0
[0.2.1]: https://github.com/hermash-git/Roselet/releases/tag/v0.2.1
[0.2.0]: https://github.com/hermash-git/Roselet/releases/tag/v0.2.0
[0.1.0]: https://github.com/hermash-git/Roselet/releases/tag/v0.1.0
