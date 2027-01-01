# Traduction française de Roselet (format Fluent : https://projectfluent.org).
# Chaque clé doit exister aussi dans en.ftl, avec les mêmes variables ($nom) :
# le test `i18n::tests` le vérifie.

## Mots partagés

key-shift = Maj

## Pages (barre latérale, palette, titres)

page-terminal = Terminal
page-hosts = Hôtes
page-sftp = Fichiers SFTP
page-tunnels = Tunnels
page-snippets = Snippets
page-keychain = Trousseau
page-settings = Réglages

## Barre latérale

nav-workspace = Espace
nav-tools = Outils
nav-security = Sécurité
vault-card-absent = Pas de trousseau
vault-card-absent-detail = Secrets non enregistrés
vault-card-locked = Trousseau verrouillé
vault-card-locked-detail = Mot de passe maître requis
vault-card-unlocked = Trousseau déverrouillé
vault-card-secrets =
    { $count ->
        [0] Aucun secret
        [one] { $count } secret
       *[other] { $count } secrets
    } · Ctrl+{ key-shift }+L

## Réglages

settings-subtitle = Les changements s'appliquent immédiatement et sont enregistrés.
settings-section-appearance = Apparence
settings-section-terminal = Terminal
settings-section-security = Sécurité
settings-section-transfer = Import et export
settings-section-updates = Mises à jour
settings-language = Langue
settings-language-hint = Langue de l'interface. « Système » suit la langue de votre ordinateur.
settings-language-system = Système ({ $lang })
settings-theme = Thème
settings-theme-hint = S'applique immédiatement, terminaux ouverts compris.
settings-theme-dark = Sombre
settings-theme-light = Clair
settings-terminal-hint = Police, taille et curseur de tous les terminaux.
settings-font = Police et taille
settings-font-size = { $size } pt
settings-font-searching = Recherche des polices installées…
settings-font-measured = Cellule mesurée : { $width } × { $height } px. Une police illisible fait revenir à { $default }.
settings-font-unreadable = Police « { $family } » illisible : retour à { $default }.
settings-cursor = Forme du curseur
settings-cursor-block = Bloc
settings-cursor-beam = Barre
settings-cursor-underline = Souligné
settings-cursor-hint = vim ou tmux peuvent la changer le temps de leur exécution.
settings-button-bar = Barre de boutons
settings-button-bar-hint = Sous le terminal des hôtes qui ont des boutons (Ctrl { $shift } B).
settings-preview = Aperçu en direct
settings-preview-warn = [WARN] disque à 80 %
settings-preview-error = [ERR] délai dépassé
settings-palette = Palette du terminal
settings-shortcuts = Raccourcis clavier
shortcut-new-tab = Nouvel onglet
shortcut-close-tab = Fermer l'onglet
shortcut-next-tab = Onglet suivant
shortcut-history = Page précédente ou suivante (aussi boutons latéraux de la souris ; clavier : hors terminal)
shortcut-copy = Copier la sélection
shortcut-paste = Coller
shortcut-lock = Verrouiller le trousseau
shortcut-button-bar = Afficher ou masquer la barre de boutons
shortcut-split-right = Diviser à droite
shortcut-split-down = Diviser en bas
shortcut-close-pane = Fermer le volet
shortcut-broadcast = Saisie dans tous les volets
shortcut-snippets = Fenêtre des snippets
settings-lock-never = Jamais
settings-auto-lock = Verrouillage automatique
settings-auto-lock-hint = Après cette durée sans clavier, clic ni molette, le trousseau se verrouille.
settings-master = Mot de passe maître
settings-master-hint = Le trousseau est rechiffré avec le nouveau mot de passe.
settings-master-no-vault = Aucun trousseau : créez-en un depuis la barre latérale (Trousseau).
settings-master-locked = Déverrouillez le trousseau pour changer son mot de passe maître.
settings-master-current = Mot de passe maître actuel
settings-master-new = Nouveau mot de passe maître (10 caractères minimum)
settings-master-confirm = Confirmation
settings-master-change = Changer le mot de passe maître
settings-master-wrong = Mot de passe maître actuel incorrect.
settings-master-changed = Mot de passe maître changé (trousseau rechiffré).
settings-not-saved = Réglages non enregistrés : { $error }

## Mots communs

common-cancel = Annuler
common-show = Afficher
common-hide = Masquer

## Trousseau (page, création, verrouillage)

auto-lock-status =
    { $minutes ->
        [0] Verrouillage automatique désactivé
        [60] Verrouillage automatique après 1 h d'inactivité
       *[other] Verrouillage automatique après { $minutes } min d'inactivité
    }
keychain-subtitle = Mots de passe, passphrases et clés SSH chiffrés localement (age, scrypt), protégés par votre mot de passe maître.
keychain-absent = Aucun trousseau
keychain-absent-detail = Créez un trousseau pour ne plus retaper vos mots de passe et passphrases. Sans lui, ils sont demandés à chaque connexion.
keychain-locked-detail = Les secrets enregistrés restent chiffrés tant que le trousseau est verrouillé.
keychain-lock-now = Verrouiller maintenant (Ctrl+{ key-shift }+L)
keychain-secret-count =
    { $count ->
        [0] Aucun secret
        [one] { $count } secret
       *[other] { $count } secrets
    }
keychain-saved-secrets = Secrets enregistrés
keychain-kind-passphrase = passphrase de la clé
keychain-kind-action = secret d’action « { $expect } »
keychain-kind-password = mot de passe
keychain-forget = Oublier
keychain-no-secret = Aucun secret enregistré : cochez « Enregistrer dans le trousseau » quand un mot de passe ou une passphrase est demandé à la connexion.
vault-create-title = Créer le trousseau
vault-create-hint = Le trousseau chiffre vos mots de passe et passphrases avec un mot de passe maître (au moins { $min } caractères). Il ne peut PAS être récupéré en cas d'oubli.
vault-create = Créer
vault-creating = Création…
vault-created = Trousseau créé. Cochez « Enregistrer dans le trousseau » à la prochaine connexion pour y garder un mot de passe.
vault-not-saved = Trousseau non enregistré : { $error }
vault-unlock = Déverrouiller
vault-unlocking = Déverrouillage…
vault-lock-prompt = Saisissez votre mot de passe maître pour continuer.
vault-skip = Continuer sans le trousseau
vault-local-only = Vos secrets sont chiffrés sur cet appareil (age, scrypt).
common-ok = Valider
common-delete = Supprimer
# Texte cité (nom d'hôte, de fichier…).
quoted = « { $text } »

## Temps écoulé

time-just-now = à l'instant
time-minutes-ago = il y a { $n } min
time-hours-ago = il y a { $n } h
time-days-ago = il y a { $n } j

## Page Hôtes

home-no-group = Sans dossier
home-summary =
    { $hosts ->
        [one] { $hosts } hôte
       *[other] { $hosts } hôtes
    } · { $groups ->
        [one] { $groups } dossier
       *[other] { $groups } dossiers
    } · { $online } en ligne maintenant
home-import-ssh-config = Importer ~/.ssh/config
home-new-host = + Nouvel hôte
home-search = Rechercher un hôte, un tag, une adresse…
home-filter-all = Tous
home-filter-online = En ligne
home-store-unreadable = Liste d'hôtes illisible, rien ne sera écrit : { $error }
home-empty = Aucun hôte
home-empty-hint = Ajoutez un hôte pour retrouver et lancer vos connexions SSH en un clic.
home-add-first = Ajouter votre premier hôte
home-no-result = Aucun résultat
home-no-result-hint = Aucun hôte ne correspond à cette recherche ou à ce filtre.
home-show-all = Tout afficher
auth-password = mot de passe
auth-key = clé SSH
auth-agent = agent SSH
home-session-open = Session ouverte
home-connected-ago = Connecté { $ago }
home-never-connected = Jamais connecté
home-add-host = + Ajouter un hôte
home-import-banner =
    { $count ->
        [one] { $count } hôte détecté dans ~/.ssh/config
       *[other] { $count } hôtes détectés dans ~/.ssh/config
    }
home-import-banner-hint = Importez-les en un clic : adresse, port, utilisateur et clé sont conservés.
home-import = Importer
menu-connect = Se connecter
menu-open-sftp = Ouvrir SFTP
menu-edit = Modifier
menu-duplicate = Dupliquer
menu-forget-secret = Oublier le secret enregistré

## Fenêtres : secret, suppression, remplacement, clé d'hôte

secret-password = Mot de passe
secret-passphrase-title = Passphrase de la clé
secret-passphrase = Passphrase
secret-remember = Mémoriser pour cette session
secret-save-to-vault = Enregistrer dans le trousseau
secret-vault-needed = Créez ou déverrouillez le trousseau (barre latérale) pour enregistrer ce secret.
delete-this-host = cet hôte
delete-title = Supprimer « { $name } » ?
delete-hint = L'hôte sera retiré de la liste. Cette action est définitive.
delete-jump-warning = Cet hôte sert de rebond à { $hosts } : ils ne pourront plus se connecter tant qu'un autre rebond n'est pas choisi.
overwrite-on-server = sur le serveur ({ $dir })
overwrite-on-computer = sur cet ordinateur ({ $dir })
overwrite-one-title = Remplacer l'élément ?
overwrite-one = « { $name } » existe déjà { $place }. Un fichier sera remplacé ; un dossier sera complété (ses fichiers de même nom remplacés).
overwrite-and-others = et { $count } autres
overwrite-many-title = Remplacer { $count } éléments ?
overwrite-many = { $names } existent déjà { $place }. Les fichiers seront remplacés ; les dossiers complétés.
overwrite-replace = Remplacer
hostkey-fingerprint = EMPREINTE · { $kind }
hostkey-unknown-title = Première connexion à ce serveur
hostkey-unknown = { $host } n'a jamais été approuvé. Vérifiez cette empreinte auprès de l'administrateur du serveur avant de continuer.
hostkey-other-type = Attention : cet hôte est déjà connu avec un AUTRE type de clé. Vérifiez d'autant plus l'empreinte.
hostkey-trust-and-connect = Faire confiance et se connecter
hostkey-changed-title = L'empreinte du serveur a changé
hostkey-changed = { $name } ({ $address }) présente une clé différente de celle enregistrée. Cela arrive après une réinstallation du serveur, mais cela peut aussi signaler une interception de votre connexion (attaque de l'homme du milieu).
hostkey-recorded = ENREGISTRÉE
hostkey-received = REÇUE MAINTENANT
hostkey-doubt = En cas de doute, vérifiez cette empreinte auprès de l'administrateur du serveur.
hostkey-retype = Pour faire confiance à la nouvelle clé, retapez le nom de l'hôte « { $name } » :
hostkey-trust-new = Faire confiance à la nouvelle clé
hostkey-cancel-connection = Annuler la connexion
hostkey-blocked = La connexion est bloquée tant que vous n'avez pas choisi.

## Palette de commandes

key-escape = Échap
palette-filter-all = Tout
palette-filter-actions = Actions
palette-group = dossier { $group }
palette-via = via { $jump }
palette-connect = Connecter
palette-open-tab = onglet ouvert
palette-go-terminal = Aller au terminal « { $title } »
palette-go-tab = Aller à « { $title } »
palette-new-host = Nouvel hôte
palette-new-snippet = Nouveau snippet
palette-new-tunnel = Nouveau tunnel
palette-page = Page { $name }
palette-open-sftp = Ouvrir le SFTP sur { $host }
palette-run-in = Exécuter dans { $title }
palette-open = Ouvrir
palette-search = Rechercher un hôte, une action, un snippet…
palette-help = ↑ ↓ naviguer      ↵ ouvrir      Tab changer de filtre      { key-escape } fermer
palette-snippets-to = vers { $title }
palette-snippets-no-session = aucune session connectée : Entrée ouvre le snippet dans sa page
palette-snippets-help = ↑ ↓ choisir      ↵ envoyer      { key-escape } fermer
palette-snippets-manage = Gérer les snippets
palette-snippets-search = Rechercher un snippet…
common-save = Enregistrer

## Formulaire d'hôte

form-error-name = Le nom est obligatoire.
form-error-address = L'adresse est obligatoire.
form-error-address-space = L'adresse ne doit pas contenir d'espace.
form-error-port = Port entre 1 et 65535.
form-error-user = L'utilisateur est obligatoire.
form-error-user-space = L'utilisateur ne doit pas contenir d'espace.
form-error-key-path = Le chemin de la clé est obligatoire.
form-error-key-missing = Fichier de clé introuvable.
form-old-key-in = Ancienne clé dans { $file }. Si le changement est légitime :
form-old-fingerprint-differs = L'empreinte approuvée avant la mise à jour de Roselet est différente. Si le changement est légitime, supprimez l'hôte puis recréez-le.
form-test-with-jump = Avec un rebond, la clé est lue et confirmée à la première connexion.
form-choose-key = Choisir une clé privée
form-edit-title = Modifier l'hôte
form-subtitle = Les mots de passe et passphrases sont chiffrés dans le trousseau, jamais en clair.
form-to-fix = à corriger
form-section-general = Général
form-section-auth = Authentification
form-section-host-key = Clé du serveur
form-testing = Test en cours…
form-test = Tester la connexion
form-name = Nom
form-name-placeholder = Serveur web
form-group = Dossier
form-group-placeholder = Client/Site
form-address = Adresse (hôte, IP ou alias)
form-address-placeholder = exemple.com ou 192.168.1.10
form-port = Port
form-protocol = Protocole
form-protocol-serial = Série
form-serial-port = Port série
form-serial-port-placeholder = /dev/ttyUSB0 ou COM3
form-serial-detected = Ports détectés
form-serial-no-ports = Aucun port détecté : tapez son nom.
form-serial-refresh = Actualiser
form-serial-baud = Débit (bauds)
form-serial-data-bits = Bits de données
form-serial-stop-bits = Bits d’arrêt
form-serial-parity = Parité
form-serial-parity-none = Aucune
form-serial-parity-odd = Impaire
form-serial-parity-even = Paire
form-serial-flow = Contrôle de flux
form-serial-flow-none = Aucun
form-telnet-warning = Telnet n’est PAS chiffré : tout ce qui est tapé ou affiché, mots de passe compris, passe en clair sur le réseau. Pas de clé d’hôte, de SFTP, de tunnels ni de rebond. À réserver à un réseau de confiance ou à un équipement qui ne connaît pas SSH.
form-user = Utilisateur
form-tags = Tags
form-tags-placeholder = prod, api (séparés par des virgules)
form-tags-hint = Les étiquettes « prod », « dev », « staging »… prennent une couleur sur la carte de l'hôte.
form-jump = Rebond (ProxyJump)
form-jump-none = Aucun (connexion directe)
form-auth-key = Clé SSH
form-auth-agent = Agent SSH
form-auth-password-hint = Le mot de passe est demandé à la connexion, ou lu dans le trousseau déverrouillé. Il n'est jamais écrit dans la liste des hôtes.
form-auth-key-hint = La passphrase éventuelle est demandée à la connexion, ou lue dans le trousseau déverrouillé.
form-auth-agent-hint = Les clés de l'agent SSH (SSH_AUTH_SOCK) sont proposées une à une ; aucun secret n'est demandé.
form-auth-agent-hint-windows = Les clés de l'agent SSH sont proposées une à une ; aucun secret n'est demandé. Agent cherché : SSH_AUTH_SOCK, puis le service « OpenSSH Authentication Agent », puis Pageant.
form-private-key = Clé privée
form-browse = Parcourir…
form-key-idle = La clé du serveur est vérifiée à chaque connexion (known_hosts) ; une première connexion demande confirmation. « Tester » permet de la voir dès maintenant.
form-key-running = Connexion au serveur…
form-key-unknown = Serveur joignable, clé jamais approuvée. Vérifiez l'empreinte auprès de l'administrateur avant de lui faire confiance :
form-key-other-type = Attention : cet hôte est déjà connu avec un AUTRE type de clé.
form-trust-key = Faire confiance à cette clé
form-key-verified = Serveur joignable, clé connue et vérifiée.
form-key-changed = LA CLÉ DU SERVEUR A CHANGÉ. Connexion bloquée : il peut s'agir d'une attaque (interception). Ne continuez pas sans vérifier auprès de l'administrateur.
form-key-received = Clé reçue :

## Tunnels

tunnels-subtitle = Redirections de ports locales (-L) et distantes (-R). Activez-les d'un clic ; elles écoutent sur 127.0.0.1 sauf choix contraire.
tunnels-new = + Nouveau tunnel
tunnels-empty = Aucun tunnel
tunnels-empty-hint = Un tunnel local (-L) rend un service du serveur accessible sur votre poste ; un tunnel distant (-R) fait l'inverse.
tunnels-empty-no-host = Ajoutez d'abord un hôte : chaque tunnel passe par un hôte enregistré.
tunnel-error-no-host = choisissez un hôte
tunnel-error-port = { $what } : nombre entre { $min } et 65535
tunnel-listen-port = port d'écoute
tunnel-dest-port = port de destination
tunnel-copy-name = { $name } (copie)
tunnel-stopped = Arrêté
tunnel-starting = Démarrage…
tunnel-running = Actif · { $duration }
tunnel-kind-local = Local  -L
tunnel-kind-remote = Distant  -R
tunnel-network = réseau
tunnel-preview = Aperçu · { $name }
tunnel-ssh-server = serveur SSH · { $address }
tunnel-your-computer = Votre ordinateur
tunnel-encrypted = tunnel SSH chiffré
tunnel-server-network = réseau du serveur
tunnel-listening = écoute { $bind }
tunnel-client = client Roselet
tunnel-local-network = réseau de ce poste
tunnel-explain-local = Toute connexion vers { $bind } sur ce poste est transmise à { $dest } en passant par { $host }.
tunnel-explain-remote = Toute connexion vers { $bind } sur { $host } revient vers { $dest }, vu depuis ce poste.
tunnel-traffic =
    Écoute effective { $bound } · trafic ↑ { $up } ↓ { $down } · { $open ->
        [one] { $open } connexion ouverte
       *[other] { $open } connexions ouvertes
    } · { $total } au total
tunnel-last-error = Dernière connexion en échec : { $error }
tunnel-exposed-warning = Attention : écoute sur { $address } — d'autres machines du réseau peuvent utiliser ce tunnel.
tunnel-stop-to-edit = Arrêtez le tunnel pour le modifier ou le supprimer.
tunnel-choose-host = Choisir un hôte
tunnel-listen-local = Port d'écoute sur ce poste
tunnel-dest-from-server = Destination (vue depuis le serveur)
tunnel-listen-remote = Port d'écoute sur le serveur
tunnel-dest-from-local = Destination (vue depuis ce poste)
tunnel-edit-title = Modifier le tunnel
tunnel-host = Hôte (serveur SSH)
tunnel-name = Nom (facultatif)
tunnel-name-placeholder = Base de données
tunnel-port-placeholder = 8080 (0 = automatique)
tunnel-exposed = Accessible depuis le réseau (écoute sur { $address })
tunnel-exposed-hint = D'autres machines du réseau pourront utiliser ce tunnel. Ne cochez que si vous savez pourquoi.

## Fichiers SFTP

sftp-subtitle = Envoyez et téléchargez des fichiers entre cet ordinateur et le serveur ; l'interface reste utilisable pendant un transfert.
sftp-nothing-selected = Aucun élément sélectionné
sftp-whole-folder = { $name }/ · dossier entier
sftp-selection =
    { $count } éléments{ $folders ->
        [0] {""}
        [one] {" "}dont { $folders } dossier
       *[other] {" "}dont { $folders } dossiers
    } · { $size }
sftp-items = { $count } éléments
sftp-transferred = « { $name } » transféré ({ $summary })
sftp-transfer-error = « { $name } » : { $error }
sftp-this-computer = Cet ordinateur
sftp-connecting = connexion…
sftp-disconnected = déconnecté
sftp-closed = fermé
sftp-upload = Envoyer →
sftp-download = ← Télécharger
sftp-in-progress = 1 en cours
sftp-done-count =
    { $count ->
        [one] { $count } terminé
       *[other] { $count } terminés
    }
sftp-failed-count =
    { $count ->
        [one] { $count } échec
       *[other] { $count } échecs
    }
sftp-transfers = Transferts
sftp-remaining = { $time } restantes
sftp-current-file = { $name } · fichier { $index }/{ $count } : { $current }
sftp-progress = { $percent } % · { $speed }/s{ $eta }
sftp-finished = Terminé · { $summary }
sftp-no-transfer = Aucun transfert pour l'instant : sélectionnez des fichiers ou dossiers (Ctrl+clic, { key-shift }+clic pour plusieurs), puis « Envoyer → » ou « ← Télécharger ».
sftp-parent = ↑ Parent
sftp-refresh = Actualiser
sftp-path = Chemin
sftp-col-name = NOM
sftp-col-size = TAILLE
sftp-col-modified = MODIFIÉ
sftp-col-permissions = DROITS
sftp-file-count =
    { $count ->
        [one] { $count } fichier
       *[other] { $count } fichiers
    }
sftp-skipped-count =
    { $count ->
        [one] { $count } ignoré
       *[other] { $count } ignorés
    }

## Snippets

snippet-error-name = Donnez un nom au snippet.
snippet-error-command = La commande est vide.
snippet-deleted =
    { $hosts ->
        [0] Snippet « { $name } » supprimé.
        [one] Snippet « { $name } » supprimé et retiré de la barre de boutons de { $hosts } hôte.
       *[other] Snippet « { $name } » supprimé et retiré de la barre de boutons de { $hosts } hôtes.
    }
snippet-saved = Snippet « { $name } » enregistré.
snippet-no-session = Aucune session connectée : rien n'a été envoyé.
snippet-sent =
    { $count ->
        [one] Snippet envoyé dans { $count } session.
       *[other] Snippet envoyé dans { $count } sessions.
    }
snippets-subtitle = Vos commandes réutilisables, tapées dans une ou plusieurs sessions ouvertes.
snippets-new = + Nouveau snippet
snippets-empty = Aucun snippet
snippets-empty-hint = Enregistrez une commande (df -h, docker compose up -d…) pour la taper en un clic dans vos sessions.
snippets-search = Rechercher un snippet…
snippets-choose = Choisissez un snippet ou créez-en un.
snippets-no-open-session = Aucune session ouverte : connectez-vous d'abord à un hôte.
snippets-choose-session = Choisissez au moins une session.
snippets-one-session = 1 session
snippets-many-sessions = { $count } sessions · confirmation avant l'envoi
snippets-run = Exécuter
snippets-run-in = Exécuter dans { $count } sessions
snippets-name = Nom du snippet
snippets-command = Commande
snippets-press-enter = Appuyer sur Entrée après l'envoi
snippets-run-in-label = Exécuter dans
snippets-confirm-title = Exécuter dans { $count } sessions ?

## Coque de l’application (app.rs)

app-no-home = dossier personnel introuvable : impossible d’enregistrer les hôtes
app-data-imported = Vos données de SSHRUST ont été copiées dans Roselet. L’ancien dossier n’a pas changé : { $folder }
app-data-not-imported = Vos données de SSHRUST n’ont pas pu être copiées dans Roselet ({ $error }). L’ancien dossier est utilisé pour cette fois ; nouvel essai au prochain lancement.
app-jump-in-progress = Une connexion par rebond est déjà en cours.
app-old-key-read-only = L’ancienne clé est dans { $file } : Roselet ne modifie pas ce fichier. La nouvelle clé sera enregistrée dans Roselet et fera foi pour cet hôte. Pour nettoyer aussi OpenSSH :
app-approved-before-update = approuvée avant la mise à jour
app-legacy-fingerprint-differs = L’empreinte approuvée avant la mise à jour de Roselet (hosts.toml) est différente.
app-new-key-not-saved = « { $name } » : la nouvelle clé n’a pas pu être enregistrée ; connexion toujours bloquée.
app-host-duplicated = Hôte dupliqué.
app-host-saved = « { $name } » enregistré.
app-jump-loop = Ce rebond passe déjà par cet hôte (boucle).
app-import-no-file = Aucun fichier { $file } : rien à importer.
app-import-unresolved-jumps = ProxyJump non repris (à régler dans le formulaire) : { $hosts }.
app-imported =
    { $added ->
        [0] Aucun hôte importé
        [one] 1 hôte importé
       *[other] { $added } hôtes importés
    } depuis ~/.ssh/config ({ $found ->
        [one] { $found } trouvé
       *[other] { $found } trouvés
    }). Testez la connexion de chacun pour approuver son empreinte.
app-lock-needs-vault = Créez d’abord un trousseau (barre latérale) pour pouvoir verrouiller.
app-no-session = Aucune session ouverte
app-no-session-hint = Choisissez un hôte et ouvrez un terminal (double-clic ou Entrée).
app-no-sftp = Aucun transfert de fichiers ouvert
app-no-sftp-hint = Ouvrez SFTP depuis la carte d’un hôte ou depuis une session.
app-see-hosts = Voir les hôtes
app-search-history = Rechercher dans l’historique
app-session-ended = terminée ({ $code })
app-session-lost = connexion perdue
app-session-error = erreur
app-sftp-failed = Connexion SFTP impossible
app-reconnect = Reconnecter
app-close = Fermer
app-connection-lost = Connexion perdue
app-connection-failed = Connexion impossible
app-retry-in = Nouvel essai dans { $seconds } s (essai { $attempt } sur 3)
app-browser-error = Impossible d’ouvrir le navigateur : { $error }
app-browser-failed = Impossible d’ouvrir le navigateur.

## Barre d’état

status-hosts = ↑↓ choisir · Entrée se connecter · Suppr supprimer · clic droit : menu
status-settings = Les réglages sont enregistrés immédiatement
status-keychain = Les secrets ne sont jamais affichés
status-snippets = Un snippet est tapé tel quel, sans séquence de contrôle ; plusieurs sessions = confirmation
status-tunnels =
    { $count ->
        [0] Aucun tunnel actif
        [one] 1 tunnel actif
       *[other] { $count } tunnels actifs
    }
status-sessions =
    { $count ->
        [0] aucune session
        [one] 1 session
       *[other] { $count } sessions
    }
status-no-vault = pas de trousseau
status-vault-locked = trousseau verrouillé
status-vault-unlocked = trousseau déverrouillé

## Onglets, rebonds, liaison des tunnels

tab-reconnected = reconnecté
tab-reconnecting = reconnexion
tab-exited = session terminée, code de sortie : { $code }
tab-error = erreur : { $error }
tunnel-link-lost = connexion perdue : { $reason }
tunnel-link-server-closed = le serveur a fermé la connexion ({ $reason })
tunnel-link-closed = connexion fermée
chain-checking-key = Vérification de la clé d’hôte de « { $name } »…
chain-no-config-dir = dossier de configuration introuvable
chain-jump-removed = « { $name } » : un rebond a été supprimé pendant la connexion.
chain-direct-refused = « { $name } » passe par un rebond : connexion interrompue, recommencez.

## Mises à jour

update-title = Mises à jour
update-current = Version installée : { $version }
update-check-now = Rechercher maintenant
update-auto = Vérifier au démarrage
update-auto-hint = Au plus une fois par jour ; contacte api.github.com, rien d’autre n’est envoyé.
update-idle = Aucune vérification depuis le lancement.
update-checking = Recherche en cours…
update-up-to-date = Roselet est à jour.
update-failed = Échec : { $error }
update-available = Roselet { $version } est disponible
update-signature-checked-first = la signature est vérifiée avant toute installation.
update-install = Télécharger et installer
update-notes = Notes de version
update-no-package = Aucun paquet signé pour ce système : installation manuelle depuis la page de la version.
update-open-page = Ouvrir la page de la version
update-downloading = Téléchargement de Roselet { $version }…
update-progress = { $percent } % · { $done } sur { $total } · puis vérification de la signature
update-verified = Roselet { $version } : signature vérifiée
update-installed = La nouvelle version est installée.
update-restart = Redémarrer Roselet
update-dmg-opened = Image disque ouverte ({ $file }) : glissez Roselet dans Applications, puis relancez-le.
update-deb-saved = Paquet enregistré dans { $file }. Installez-le dans un terminal :
update-card-title = Version { $version } disponible
update-card-downloading = Téléchargement…
update-card-ready = Prête à finir
update-card-see-settings = Voir dans les réglages
update-check-interrupted = vérification interrompue
update-install-interrupted = installation interrompue
update-restart-failed = relance impossible ({ $error }) : relancez Roselet vous-même
update-bad-json = réponse de GitHub illisible : { $error }
update-http-status = le serveur a répondu { $code }
update-rate-limited = GitHub limite les demandes sans compte (60 par heure depuis votre adresse) : réessayez dans { $minutes } min
update-too-large = réponse trop volumineuse
update-connection-failed = connexion impossible ({ $error })
update-bad-public-key = clé publique invalide
update-unreadable-signature = signature illisible : fichier refusé
update-invalid-signature = signature invalide : fichier refusé
update-signature-other-file = la signature ne correspond pas à ce fichier : refusé
update-download-interrupted = téléchargement interrompu ({ $error })
update-no-appimage = AppImage introuvable
update-installer-failed = impossible de lancer l’installateur : { $error }
update-dmg-failed = impossible d’ouvrir l’image disque : { $error }
update-write-failed = écriture de { $file } : { $error }
update-replace-failed = remplacement de { $file } : { $error }

## Erreurs du cœur SSH (errors.rs)

err-connect = connexion à { $addr } impossible : { $error }
err-host-key-mismatch = empreinte de l’hôte inattendue : attendue { $expected }, reçue { $actual }
err-unknown-host-key = clé d’hôte inconnue pour { $host }:{ $port } ({ $key_type }, { $fingerprint })
err-unknown-host-key-other-types = {" "}; l’hôte est connu avec un autre type de clé
err-host-key-changed = la clé d’hôte de { $host }:{ $port } a CHANGÉ (reçue { $fingerprint }, autre clé enregistrée dans { $file }) : connexion bloquée
err-known-hosts = fichier de clés d’hôtes { $file } illisible : { $error }
err-auth-rejected = authentification refusée pour « { $user } » ({ $method })
err-method-password = mot de passe
err-method-public-key = clé publique
err-method-agent = agent SSH
err-key-needs-passphrase = la clé { $file } est protégée par une passphrase
err-wrong-passphrase = passphrase incorrecte pour la clé { $file }
err-key-load = impossible de charger la clé { $file } : { $error }
err-tunnel-bind = écoute sur { $addr } impossible : { $error }
err-tunnel-refused = le serveur refuse d’écouter sur { $address }:{ $port } (redirections interdites ou port déjà pris)
err-tunnel-bind-address = tunnel invalide : l’adresse d’écoute doit être une adresse IP (ex. 127.0.0.1)
err-tunnel-name = tunnel invalide : le nom est trop long ou contient des caractères de contrôle
err-tunnel-dest-port = tunnel invalide : le port de destination doit être compris entre 1 et 65535
err-tunnel-dest-host = tunnel invalide : l’hôte de destination est vide ou contient des espaces
err-sftp = SFTP : { $error }
err-sftp-in-file = SFTP : « { $file } » : { $error }
err-sftp-not-found = fichier ou dossier introuvable
err-sftp-permission = permission refusée
err-sftp-no-space = plus d’espace disque sur le serveur
err-sftp-timeout = le serveur SFTP ne répond pas
err-sftp-failed = échec : { $error }
err-local-io = fichier local { $file } : { $error }
err-cancelled = transfert annulé
err-channel-refused = le serveur a refusé { $request }
err-request-pty = le terminal (PTY)
err-request-shell = le shell
err-request-sftp = le service SFTP
err-agent = agent SSH : { $error }
err-agent-no-env = aucun agent SSH (variable SSH_AUTH_SOCK absente)
err-agent-no-socket = socket de l’agent SSH introuvable
err-agent-unreachable = agent SSH injoignable ({ $pipe }) : { $error }
err-agent-not-running = aucun agent SSH : démarrez le service « OpenSSH Authentication Agent » (ssh-agent) ou Pageant
err-agent-unsupported = l’agent SSH n’est pas pris en charge sur ce système
err-agent-empty = l’agent SSH ne contient aucune clé
err-timeout = délai dépassé en se connectant à { $addr }
err-serial = port série { $port } : { $error }
err-serial-missing = le port série { $port } n’existe pas (appareil débranché ou nom erroné)
err-serial-busy = le port série { $port } est occupé ou indisponible (un autre programme l’utilise ?) : { $error }
err-serial-denied = accès refusé au port série { $port } : { $error }. Sous Linux, ajoutez votre compte au groupe « dialout » puis rouvrez la session.
err-jump = rebond « { $jump } » : { $error }
err-jump-refused = le rebond { $jump } n’a pas pu joindre { $target } : { $reason }
err-refusal-prohibited = redirections interdites (AllowTcpForwarding)
err-refusal-unreachable = destination injoignable
err-refusal-local-unreachable = destination injoignable depuis ce poste ({ $error })
err-forward = { $host }:{ $port } : { $reason }
err-ssh = erreur SSH : { $error }
err-close-exited = session terminée
err-close-lost = connexion perdue : { $reason }
err-close-server = connexion fermée par le serveur
err-close-server-message = connexion fermée par le serveur : { $message }
err-lost-keepalive = le serveur ne répond plus (keepalive sans réponse)
err-lost-inactivity = inactivité prolongée
err-lost-network = erreur réseau ({ $error })
err-lost-device = port série interrompu : câble ou adaptateur débranché ? ({ $error })
err-lost-cut = la connexion a été coupée
err-lost-interrupted = connexion interrompue

## Erreurs du fichier d’hôtes et des rebonds

err-store-io = impossible de lire ou d’écrire { $file } : { $error }
err-store-parse = fichier d’hôtes illisible ({ $file }) : { $error }
err-store-encode = impossible d’encoder les hôtes : { $error }
err-store-version = format de fichier d’hôtes non pris en charge (version { $version })
err-jump-missing = le rebond de « { $name } » n’existe plus (hôte supprimé) : choisissez-en un autre
err-jump-loop = les rebonds de « { $name } » forment une boucle
err-jump-too-long = plus de { $max } rebonds pour « { $name } »
err-import = lecture de { $file } impossible : { $error }

## Erreurs du trousseau

err-vault-exists = un trousseau existe déjà ({ $file })
err-vault-not-found = aucun trousseau ({ $file })
err-vault-wrong-password = mot de passe maître incorrect
err-vault-corrupted = trousseau endommagé ou modifié : { $error }
err-vault-too-costly = ouverture refusée : ce fichier demande beaucoup plus de calcul que ceux de Roselet
err-vault-version = format de trousseau non pris en charge (version { $version })
err-vault-io = lecture ou écriture du trousseau { $file } impossible : { $error }
err-vault-encrypt = chiffrement impossible : { $error }
err-master-too-short = Au moins { $min } caractères.
err-master-mismatch = Les deux saisies ne correspondent pas.

## Surlignage de mots-clés (Réglages › Surlignage, formulaire d’hôte)

settings-section-highlighting = Surlignage
settings-hl-presets = Préréglages réseau
settings-hl-presets-hint = Colorent les états, adresses et interfaces des équipements réseau et des serveurs. Seul l’affichage change, jamais ce que le serveur envoie.
settings-hl-rules = Règles personnelles
settings-hl-rules-hint = Pour toutes les sessions, après les règles propres à l’hôte et avant les préréglages. La première règle qui colore un mot l’emporte.
form-section-highlighting = Surlignage
form-highlighting-hint = Règles propres à cet hôte, prioritaires sur les règles personnelles et les préréglages (Réglages › Surlignage). Enregistrées avec l’hôte.
form-section-buttons = Boutons
form-buttons-hint = Snippets affichés en boutons sous le terminal de cet hôte ; un clic envoie la commande dans la session affichée. Enregistrés avec l’hôte.
buttons-edit = Modifier
buttons-more = Autres boutons de la barre
buttons-none = Aucun bouton : la barre n’est pas affichée pour cet hôte.
buttons-no-snippets = Aucun snippet enregistré : crée-les d’abord dans la page Snippets.
buttons-full = { $max } boutons au plus.
buttons-all-used = Tous les snippets sont déjà dans la barre.
buttons-add = Ajouter un bouton…
hl-preset-warning = Avertissements
hl-preset-negative = États négatifs, erreurs
hl-preset-positive = États positifs
hl-preset-ipv4 = Adresses IPv4
hl-preset-ipv6 = Adresses IPv6
hl-preset-mac = Adresses MAC
hl-preset-interface = Noms d’interfaces
hl-color-red = Rouge
hl-color-green = Vert
hl-color-yellow = Jaune
hl-color-blue = Bleu
hl-color-magenta = Magenta
hl-color-cyan = Cyan
hl-kind-word = Mot
hl-kind-regex = Expression
hl-no-rules = Aucune règle.
hl-pattern-placeholder = Mot ou expression à colorer
hl-add = Ajouter
hl-regex-hint = Expression régulière : la casse est ignorée sauf si elle contient une majuscule ; \b marque une limite de mot ; ^ et $ ne marquent pas le début et la fin de ligne.
hl-error-empty = Saisissez un mot ou une expression.
hl-error-too-long = { $max } caractères au plus.
hl-error-invalid = Expression invalide : { $detail }
hl-error-too-many = { $max } règles au plus.

## Échange de clés post-quantique (barre d’état)

status-post-quantum = Post-quantique
status-not-post-quantum = Non post-quantique

## Journal de session (Réglages › Journaux, formulaire d’hôte, en-tête de session)

log-full-screen = [application plein écran (vim, htop…) : non journalisée]
log-lost = [{ $count } octets perdus : le disque ne suivait pas]
log-failed = Journal impossible : { $error }
log-pill = Journal
log-warning = Le journal contient en clair tout ce que le serveur affiche, y compris d’éventuels secrets (mot de passe affiché, clé, jeton). Sous Linux et macOS, les fichiers ne sont lisibles que par toi (0600) ; ils ne sont pas chiffrés.
form-section-logging = Journal
form-logging-hint = Écrit la sortie des sessions terminal de cet hôte dans un fichier texte, sans couleurs. Appliqué à la prochaine connexion.
form-logging-switch = Journaliser les sessions de cet hôte
form-logging-all = Toutes les sessions sont déjà journalisées (Réglages › Journaux).
form-logging-where = Dossier, nom des fichiers et rotation : Réglages › Journaux.
settings-section-logging = Journaux
settings-log-hint = Sortie des sessions terminal en texte brut, sans séquences ANSI ; les applications plein écran ne sont pas journalisées. Appliqué à la prochaine connexion.
settings-log-all = Journaliser toutes les sessions
settings-log-per-host = Sinon, seules les sessions des hôtes qui le demandent (formulaire d’hôte › Journal) sont journalisées.
settings-log-folder = Dossier
settings-log-choose = Choisir…
settings-log-default = Par défaut
settings-log-name = Nom des fichiers
settings-log-name-hint = Variables : { $variables }. Exemple : { $example }
settings-log-timestamps = Horodater chaque ligne
settings-log-rotation = Nouveau fichier après
settings-log-size = { $size } Mo
settings-log-rotation-hint = La suite va dans nom.2.log, nom.3.log… Aucun fichier n’est jamais supprimé.

## Volets côte à côte (étape 21)
panes-split = Diviser
panes-close = Fermer le volet
panes-max = { $max } volets au plus.
panes-empty = Volet vide
panes-empty-hint = Cliquez sur un onglet ou glissez-le ici.
panes-broadcast = Saisie partagée
panes-broadcast-on = Saisie envoyée aux { $count } volets
panes-broadcast-stop = Arrêter
panes-broadcast-needs-two = La saisie partagée demande au moins deux volets.

## Dossiers imbriqués et réglages hérités (étape 22)
home-folder-settings = Réglages du dossier
app-folder-saved = Dossier « { $name } » enregistré.
form-folder-title = Réglages du dossier « { $path } »
form-folder-subtitle = Valeurs reprises par les hôtes et les sous-dossiers ; un champ vide laisse passer celle du dossier parent.
form-folder-hint = La valeur propre d’un hôte l’emporte toujours sur celle de son dossier. Sous-dossier : « Client/Site » dans le champ Dossier de l’hôte.
form-inherited = hérité : { $value }
form-color = Couleur de repère
form-color-none = Aucune
form-color-inherited = Celle du dossier ({ $color })
form-color-hint = Cadre de l’onglet et trait sur la carte de l’hôte, par exemple rouge pour la production.
form-jump-inherited = Celui du dossier ({ $name })
form-auth-inherit = Dossier
form-auth-inherit-hint = Méthode du dossier : { $method }. Sans dossier qui en définit une : mot de passe.
form-folder-highlighting-hint = Règles appliquées aux hôtes du dossier, après leurs propres règles et avant les règles personnelles et les préréglages.
form-folder-buttons-hint = Barre de boutons des hôtes du dossier qui n’en ont pas.
form-buttons-inherited =
    { $count ->
        [one] Barre vide : celle du dossier s’affiche ({ $count } bouton).
       *[other] Barre vide : celle du dossier s’affiche ({ $count } boutons).
    }
form-folder-logging-switch = Journaliser les sessions des hôtes de ce dossier
form-logging-inherited = Déjà journalisé par un dossier parent.

## Actions à la connexion (étape 23)

form-section-actions = Actions
form-actions-hint = Après l’ouverture de la session, chaque action attend un texte affiché par le serveur puis envoie une commande ou un secret du trousseau, dans l’ordre. Un texte jamais vu dans son délai arrête la chaîne.
form-folder-actions-hint = Actions à la connexion des hôtes du dossier qui n’en ont pas.
form-actions-inherited =
    { $count ->
        [one] Aucune action propre : celle du dossier s’exécute ({ $count } action).
       *[other] Aucune action propre : celles du dossier s’exécutent ({ $count } actions).
    }
logon-none = Aucune action à la connexion.
logon-waits = attendre « { $expect } » ({ $kind }, { $secs } s)
logon-sends-secret = secret du trousseau
logon-wait-for = Attendre
logon-then-send = Puis envoyer
logon-timeout = Délai
logon-seconds = secondes
logon-command = Commande
logon-secret = Secret
logon-expect-placeholder = Texte affiché, par exemple Password: ou #
logon-send-placeholder = Commande, par exemple terminal length 0
logon-secret-hint = Demandé à la première connexion, puis pris dans le trousseau s’il y est enregistré. Jamais écrit dans hosts.toml.
logon-add = Ajouter l’action
logon-regex-hint = Expression régulière cherchée dans le texte affiché depuis le dernier envoi : ^ et $ en marquent le début et la fin (une invite en fin de texte : [>#]\s*$).
logon-error-empty = Indique le texte à attendre.
logon-error-long = Texte trop long ({ $max } caractères au plus).
logon-error-regex = Expression invalide : { $error }
logon-error-too-many = { $max } actions au plus.
logon-error-send = Indique la commande à envoyer, ou choisis « Secret ».
logon-error-timeout = Délai en secondes, de 1 à { $max }.
logon-pill = Actions { $current }/{ $total }
logon-stop = Arrêter
logon-stopped = Actions à la connexion arrêtées.
logon-timed-out = Action { $index } : « { $expect } » non vu après { $secs } s, actions arrêtées.
logon-invalid = Action { $index } : texte attendu invalide ({ $error }), actions arrêtées.
logon-no-secret = Action { $index } : secret non fourni, actions arrêtées.
secret-action-title = Secret pour « { $expect } »
secret-action = Secret de l’action

# Telnet (étape 24)
telnet-unencrypted = Telnet · non chiffré
transport-ssh-only = « { $name } » n’est pas un hôte SSH : SFTP et tunnels demandent SSH.
serial-pill = Série · { $line }
secret-telnet-cleartext = Telnet : ce secret partira EN CLAIR sur le réseau. Il n’est ni mémorisé ni enregistré dans le trousseau, il sera redemandé à chaque connexion.
# Mots de passe de serveur à la demande (étape 25)
form-section-passwords = Mots de passe
form-passwords-hint = Mots de passe tapés DANS la session au besoin (sudo, su, enable…), jamais sans un geste de ta part : Ctrl+Maj+P, bouton « Mot de passe » de l’en-tête, palette, ou clic sur la proposition quand une invite apparaît. Ils sont gardés dans le trousseau.
form-folder-passwords-hint = Mots de passe des hôtes du dossier qui n’en ont pas.
form-passwords-inherited =
    { $count ->
        [0] Aucun mot de passe propre.
        [one] Aucun mot de passe propre : celui du dossier est proposé ({ $count } mot de passe).
       *[other] Aucun mot de passe propre : ceux du dossier sont proposés ({ $count } mots de passe).
    }
form-passwords-telnet = Telnet : un mot de passe tapé ici part EN CLAIR sur le réseau. Il n’est jamais pris dans le trousseau : il est demandé à chaque envoi.
passwords-error-too-many = { $max } mots de passe au plus.
passwords-error-name = Donne un nom au mot de passe (par exemple « sudo »).
passwords-secret-pending = sera enregistré dans le trousseau
passwords-secret-stored = dans le trousseau
passwords-secret-asked = demandé au premier envoi
passwords-usual-prompts = invites habituelles
passwords-own-prompt = invite « { $prompt } »
passwords-none = Aucun mot de passe.
passwords-name-placeholder = sudo
passwords-prompt-placeholder = vide = invites habituelles ([sudo] password for…, Password:)
passwords-secret-placeholder = vide = demandé au premier envoi
passwords-name = Nom
passwords-prompt = Invite
passwords-secret = Mot de passe
passwords-enter = Appuyer sur Entrée après
passwords-add = Ajouter
passwords-hint = Le mot de passe n’est jamais affiché ni écrit en clair : il va dans le trousseau (s’il est verrouillé, il sera demandé au premier envoi).
passwords-vault-closed = Trousseau verrouillé : les mots de passe saisis n’ont pas été enregistrés, ils seront demandés au premier envoi.
passwords-type = Mot de passe
passwords-bar = Le serveur demande un mot de passe.
passwords-bar-type = Taper « { $name } » (Ctrl+Maj+P)
passwords-bar-other = Autre…
passwords-bar-dismiss = Ignorer
palette-filter-passwords = Mots de passe
palette-type-password = Taper le mot de passe « { $name } »
secret-session-password-title = Mot de passe « { $name } »
secret-session-password = Mot de passe à taper dans la session
secret-docker-sudo-title = Utiliser sudo pour Docker ?
secret-docker-sudo = Mot de passe sudo
secret-docker-sudo-info = Docker refuse cet utilisateur. Roselet peut lancer Docker avec sudo : le mot de passe est donné à sudo sur le serveur, jamais au plugin, et gardé pour cette connexion seulement. Accès root. Annuler = Docker sans sudo.
secret-files-sudo-title = Utiliser sudo pour les fichiers de la stack ?
secret-files-sudo-info = Le dossier de cette stack est réservé à root. Roselet peut l’ouvrir avec sudo : le mot de passe est donné à sudo sur le serveur, jamais au plugin, et gardé pour cette connexion seulement. Accès root. Annuler = le fichier reste fermé.
secret-docker-sudo-retry = Mot de passe refusé par sudo.
secret-docker-sudo-saved = Utiliser « { $name } »
keychain-kind-session-password = mot de passe « { $name } »
settings-password-prompts = Proposer les mots de passe enregistrés
settings-password-prompts-hint = Quand une invite de mot de passe apparaît, une barre propose de taper celui de l’hôte. Rien n’est jamais envoyé sans un clic.

## Plugins (étape 27a)
nav-plugins = Plugins
settings-section-plugins = Plugins
status-plugin = Plugin « { $name } » · non officiel · ne voit aucun secret de Roselet
palette-plugin-section = { $name }
palette-plugin-detail = Plugin { $plugin }
plugin-permission-hosts-read = Lire la liste des hôtes (noms, adresses, utilisateurs ; jamais de secret)
plugin-permission-storage = Garder ses propres données (1 Mio au plus)
plugin-editor-position = Ligne { $line }, colonne { $column } · { $lines ->
        [0] { $lines } ligne
        [one] { $lines } ligne
       *[other] { $lines } lignes
    }
plugin-editor-full = Texte trop long : la dernière modification a été refusée (60 Ko au plus).
plugin-permission-docker = Utiliser Docker sur les hôtes choisis (par la connexion SSH)
plugin-permission-docker-files = Lire et modifier les fichiers compose et .env des stacks de ces hôtes
plugin-permission-tailscale-read = Lire l’état Tailscale de cet ordinateur (noms, adresses et tags des machines ; jamais de clé)
plugin-permission-hosts-propose = Proposer des hôtes à ajouter (Roselet vous demande à chaque fois ; ne supprime ni ne modifie aucun hôte)
plugins-docker-root = Accès Docker = accès root : ce plugin pourra tout faire sur les hôtes cochés (lancer des conteneurs, lire leurs fichiers).
plugins-docker-hosts = Hôtes où Docker est permis :
plugins-docker-no-host = Aucun hôte SSH enregistré.
err-plugin-docker-host = Docker n’est pas permis sur cet hôte (à cocher dans la carte du plugin)
docker-link-lost = connexion SSH perdue
docker-link-failed = Docker sur { $name } : { $error }
docker-shell-title = Ouvrir un shell dans « { $container } » sur { $host } ?
docker-shell-body = Le plugin « { $plugin } » demande à ouvrir un terminal dans ce conteneur. Ce que vous y tapez s’exécute dans le conteneur ; le plugin ne voit pas ce terminal.
docker-shell-sudo = Cet hôte joint Docker par sudo : sudo vous demandera votre mot de passe dans le terminal.
docker-shell-open = Ouvrir le shell
docker-shell-busy = Une connexion vers { $name } est déjà en cours : réessayez dans un instant.
proposed-hosts-title = { $plugin } propose { $count ->
    [0] { $count } hôte
    [one] un hôte
   *[other] { $count } hôtes
}
proposed-hosts-body = Ils seront ajoutés au dossier « { $folder } ». Rien d’autre ne change, et la clé de chaque hôte est confirmée à la première connexion.
proposed-hosts-more = …et { $count } de plus
proposed-hosts-existing = { $count ->
    [0] Aucune machine déjà présente.
    [one] Une machine est déjà dans vos hôtes (même adresse) : laissée telle quelle.
   *[other] { $count } machines sont déjà dans vos hôtes (même adresse) : laissées telles quelles.
}
proposed-hosts-add = { $count ->
    [0] Ajouter
    [one] Ajouter l’hôte
   *[other] Ajouter { $count } hôtes
}
plugin-gone = Plugin introuvable
plugin-gone-detail = La liste des plugins a changé. Ouvrez Réglages › Plugins.
plugin-unofficial = Plugin non officiel
plugin-header-detail = { $section } · par { $author } · Roselet n’en est pas responsable
plugin-author-unknown = auteur inconnu
plugin-settings-link = Réglages du plugin
plugin-stopped = Plugin arrêté : { $reason }
plugin-restart = Redémarrer le plugin
plugin-loading = Démarrage du plugin…
plugin-refused = Demande « { $request } » refusée : { $reason }
plugins-warning = Un plugin est un programme écrit par quelqu’un d’autre. Il tourne isolé : il ne voit aucun secret de Roselet, n’a accès ni aux fichiers ni au réseau, et ne fait que ce que vous lui permettez ci-dessous.
plugins-folder = Dossier des plugins (un sous-dossier par plugin : plugin.toml et plugin.wasm)
plugins-rescan = Actualiser
plugins-none = Aucun plugin installé.
plugins-status-new = À autoriser
plugins-status-changed = Modifié : à autoriser à nouveau
plugins-status-more = Demande de nouvelles permissions
plugins-status-disabled = Désactivé
plugins-status-stopped = Arrêté
plugins-status-on = Actif
plugins-author = Auteur : { $author }
plugins-no-permission = Ce plugin ne demande aucune permission.
plugins-ask-warning = Plugin NON OFFICIEL : Roselet n’a pas vérifié ce programme et n’en est pas responsable. Ne l’autorisez que si vous faites confiance à son auteur.
plugins-ask-permissions = Permissions demandées (vous pouvez en refuser) :
plugins-approve = Autoriser et activer
plugins-cancel = Annuler
plugins-changed-detail = Le fichier du plugin a changé depuis votre accord : il ne tourne plus tant que vous ne l’autorisez pas à nouveau.
plugins-more-detail = Cette version demande en plus : { $permissions }.
plugins-review = Examiner et autoriser…
plugins-enabled = Activé
plugins-forget = Retirer l’autorisation
plugins-rejected = Dossier « { $folder } » ignoré : { $reason }
plugins-approvals-unreadable = Fichier des autorisations illisible, aucun plugin ne tourne : { $error }
plugins-save-failed = Autorisation non enregistrée : { $error }
err-plugin-folder = le dossier « { $folder } » contient le plugin « { $id } » : ils doivent porter le même nom
err-plugin-missing = { $file } manquant
err-plugin-too-large = module trop gros ({ $size } Mo, 32 au plus)
err-plugin-changed = le module a changé depuis l’autorisation
err-plugin-io = lecture impossible : { $error }
err-manifest-syntax = plugin.toml illisible : { $error }
err-manifest-id = identifiant « { $id } » invalide (3 à 40 caractères : a-z, 0-9, -)
err-manifest-version = version « { $version } » invalide (attendu : x.y.z)
err-plugin-api = écrit pour l’API de plugins { $found }, cette version de Roselet comprend la { $supported }
err-plugin-newer-api = ce plugin demande une version plus récente de Roselet (API de plugins { $api })
err-manifest-name = nom « { $name } » invalide (1 à 32 caractères)
err-manifest-reserved = « { $name } » est un nom réservé à Roselet
err-manifest-sections = trop de sections ({ $count }, 2 au plus)
err-manifest-section-id = identifiant de section « { $id } » invalide ou en double
err-manifest-duplicate = permission « { $permission } » demandée deux fois
err-plugin-invalid = module WebAssembly invalide : { $error }
err-plugin-imports = le module demande { $imports } : un plugin ne peut rien importer
err-plugin-export = export manquant ou incorrect : { $export }
err-plugin-start = démarrage impossible : { $error }
err-plugin-too-long = il a calculé trop longtemps sans répondre
err-plugin-memory = il a voulu trop de mémoire (64 Mio au plus)
err-plugin-crashed = il a planté ({ $error })
err-plugin-bad-response = réponse invalide ({ $error })
err-plugin-stopped = il est déjà arrêté
err-plugin-loop = il a enchaîné les demandes sans fin
err-plugin-not-granted = permission non accordée ({ $permission })
err-plugin-storage-key = clé de stockage invalide
err-plugin-storage-full = stockage plein (1 Mio au plus)
err-plugin-storage-io = stockage non enregistré : { $error }
err-manifest-public-key = clé publique invalide (une clé publique minisign est attendue)
err-package-repo = « { $repo } » n’est pas un dépôt GitHub (attendu : auteur/nom)
err-package-json = description de la release illisible : { $error }
err-package-tag = l’étiquette « { $tag } » de la release n’est pas une version (attendu : v1.2.3)
err-package-none = la release ne contient aucun plugin pour la version { $version }
err-package-several = la release contient plusieurs plugins pour la version { $version }
err-package-missing = { $file } manque dans la release
err-package-too-large = { $file } est trop gros ({ $size } octets)
err-package-not-text = { $file } n’est pas du texte UTF-8
err-package-no-key = le manifeste n’a pas de public_key : un plugin installé depuis GitHub doit être signé
err-package-key-changed = le plugin est maintenant signé par la clé { $found }, pas par la clé { $pinned } retenue à l’installation. Pour accepter la nouvelle clé, désinstallez le plugin puis réinstallez-le.
err-package-bad-signature = signature invalide pour { $file }
err-package-other-file = la signature de { $file } nomme un autre fichier
err-package-id = le manifeste est celui du plugin « { $manifest } », la release celui de « { $release } »
err-package-version = le manifeste est pour la version { $manifest }, la release pour la { $release }
err-package-not-newer = la version { $found } n’est pas plus récente que la { $installed } installée
plugins-install-title = Installer depuis GitHub
plugins-install-placeholder = auteur/dépôt
plugins-install-button = Installer
plugins-install-fetching = Recherche dans github.com/{ $repo }…
plugins-install-failed = Installation impossible : { $error }
plugins-install-none = aucune release publiée dans github.com/{ $repo }
plugins-install-insecure = adresse de téléchargement refusée (https obligatoire) : { $url }
plugins-install-from = Depuis github.com/{ $repo } · version { $version } · signatures vérifiées
plugins-install-key = Clé de l’auteur : { $key }. Elle est retenue : les mises à jour devront être signées par elle.
plugins-update-key = Mise à jour de la version { $version }, signée par la clé retenue { $key }
plugins-install-confirm = Installer et autoriser
plugins-update-confirm = Mettre à jour vers { $version }
plugins-install-conflict = un plugin « { $id } » est déjà là (copié à la main ou installé depuis un autre dépôt) : désinstallez-le d’abord
plugins-install-done = Plugin « { $name } » { $version } installé
plugins-source-github = Installé depuis github.com/{ $repo } · clé { $key }
plugins-source-manual = Installé à la main (dossier des plugins)
plugins-check-update = Rechercher une mise à jour
plugins-up-to-date = « { $name } » est à jour ({ $version })
plugins-rollback = Revenir à la version { $version }
plugins-uninstall = Désinstaller
plugins-uninstall-confirm = Désinstaller « { $name } » ? Ses fichiers et ses données seront effacés.
plugins-uninstall-yes = Désinstaller
plugins-action-failed = Opération impossible : { $error }
plugins-rolled-back = Plugin « { $name } » revenu à la version { $version }
plugins-uninstalled = Plugin « { $name } » désinstallé

# Page Plugins (27b-1b)
page-plugins = Plugins
plugins-subtitle = Installez, autorisez et mettez à jour les plugins. Chacun tourne isolé et ne fait que ce que vous lui permettez.
status-plugins = Plugins : installation, autorisations et mises à jour
plugins-moved = La gestion des plugins a sa propre page, dans la barre de gauche.
plugins-open-page = Ouvrir la page Plugins
plugins-section-display = Section « { $section } » : ouvrir en
plugins-display-page = Page
plugins-display-popup = Fenêtre
plugin-popup-close = Fermer
palette-install-plugin = Installer un plugin depuis GitHub

# Plugins officiels et mises à jour (27b-2)
plugin-official = Plugin officiel
plugin-header-detail-official = { $section } · par { $author } · plugin officiel vérifié par Roselet
status-plugin-official = Plugin « { $name } » · officiel · ne voit aucun secret de Roselet
plugins-install-official-key = Signé par la clé « plugins » de Roselet.
plugins-official-note = Plugin OFFICIEL : son dépôt est dans la liste signée de Roselet et ce paquet est signé par la clé « plugins ». Il tourne isolé, comme les autres, et ne fait que ce que vous lui permettez.
plugins-checking = Vérification de la liste officielle et des mises à jour…
plugins-check-failed = Vérification impossible : { $error }
plugins-official-unavailable = Liste officielle pas encore disponible : tous les plugins sont communautaires.
plugins-official-list = Liste officielle n° { $serial } vérifiée.
plugins-official-none = Liste officielle pas encore téléchargée.
plugins-catalog-title = Plugins officiels
plugins-catalog-unavailable = La liste officielle n’est pas encore vérifiée : cliquez sur « Vérifier maintenant ».
plugins-catalog-empty = Aucun plugin officiel pour l’instant.
plugins-catalog-installed = Installé
plugins-catalog-update = Mettre à jour
plugins-check-now = Vérifier maintenant
plugins-revoked = La version { $version } de ce plugin a été retirée : elle ne se lance plus. Mettez-le à jour ou désinstallez-le.
plugins-update-available = Mise à jour disponible : { $version }
plugins-update-now = Mettre à jour
nav-plugin-updates = { $count } ↑
err-package-reserved = L’identifiant « { $id } » est réservé au plugin officiel publié par { $official }.
err-package-revoked = La version { $version } de « { $id } » a été retirée de la distribution.
err-official-signature = Liste officielle refusée : { $error }
err-official-syntax = Liste officielle illisible : { $error }
err-official-entry = Liste officielle refusée, entrée invalide : { $entry }
err-official-older = Liste officielle n° { $found } refusée : plus ancienne que la liste n° { $known } déjà retenue.

## Étape 30 · Terminal local
local-label = Local
local-pill = Local · cette machine
local-open = + Terminal local
palette-open-local = Ouvrir un terminal local
settings-local-shell = Shell local
settings-local-shell-hint = Programme puis arguments, pour les prochains onglets locaux (Ctrl { $shift } N). Vide = shell du système.
err-local-shell = impossible de lancer le shell local « { $program } » : { $error }
app-session-ended-title = Session terminée
local-ended = Le shell local s’est arrêté.
local-ended-code = Le shell local s’est arrêté (code { $code }).
local-restart = Relancer

## Réglages › Import et export

transfer-export-title = Exporter
transfer-export-hint = Un fichier chiffré avec vos hôtes, dossiers, snippets, tunnels, clés de serveur approuvées et réglages, à ouvrir sur une autre machine. Vos fichiers de clé SSH et vos plugins n'en font pas partie ; les clés SSH du trousseau partent avec ses secrets.
transfer-password = Mot de passe du fichier ({ $min } caractères minimum)
transfer-with-secrets = Ajouter les secrets et les clés SSH du trousseau
transfer-secrets-warning = Le fichier contiendra tous vos mots de passe et les clés SSH du trousseau : qui a le fichier et son mot de passe a tout. Retapez votre mot de passe maître pour confirmer.
transfer-secrets-closed = Les secrets du trousseau ne partent pas. Pour les ajouter, ouvrez d'abord le trousseau.
transfer-export = Exporter…
transfer-exporting = Export en cours…
transfer-exported = Export enregistré : { $file }
transfer-file-kind = Export Roselet
transfer-import-title = Importer
transfer-import-hint = Rien n'est supprimé, et rien n'est écrit avant que vous ayez vu ce qui va changer.
transfer-choose = Choisir un fichier…
transfer-file-password = Mot de passe du fichier
transfer-open = Ouvrir
transfer-opening = Ouverture…
transfer-unreadable = Impossible de lire { $file } : { $error }
transfer-too-big = Ce fichier dépasse { $size } Mo : ce n'est pas un export de Roselet.
transfer-wrong-password = Mot de passe du fichier incorrect.
transfer-damaged = Ce fichier n'est pas un export de Roselet, ou il est endommagé : { $error }
transfer-newer = Ce fichier vient d'une version plus récente de Roselet : mettez l'application à jour.
transfer-counts = { $added } à ajouter · { $same } identiques · { $different } différents
transfer-hosts = Hôtes
transfer-folders = Réglages de dossier
transfer-snippets = Snippets
transfer-server-keys = Clés de serveur
transfer-secrets = Secrets
transfer-conflict = Quand un élément existe des deux côtés avec un contenu différent
transfer-keep-mine = Garder les miens
transfer-take-theirs = Prendre ceux du fichier
transfer-with-settings = Importer aussi les réglages (langue, thème, police, surlignage…)
transfer-open-keychain = Le trousseau n'est pas ouvert : les secrets de ce fichier ne seront pas importés. Ouvrez-le, ou importez le même fichier une deuxième fois plus tard.
transfer-key-files =
    { $count ->
        [one] { $count } hôte ou dossier utilise un fichier de clé SSH, qui n'est pas dans l'export : copiez-le vous-même.
       *[other] { $count } hôtes ou dossiers utilisent un fichier de clé SSH, qui n'est pas dans l'export : copiez-les vous-même.
    }
transfer-dropped-jumps = Rebond non repris (absent du fichier, ou boucle) : { $names }
transfer-own-file = N'importez qu'un fichier que vous avez exporté vous-même : il peut contenir des adresses de serveurs et des commandes envoyées à la connexion.
transfer-import = Importer
transfer-imported =
    { $hosts ->
        [0] Import terminé : rien de nouveau à ajouter.
        [one] Import terminé : { $hosts } élément ajouté.
       *[other] Import terminé : { $hosts } éléments ajoutés.
    }
transfer-replaced =
    { $count ->
        [one] { $count } élément remplacé par celui du fichier.
       *[other] { $count } éléments remplacés par ceux du fichier.
    }
transfer-imported-secrets =
    { $count ->
        [one] { $count } secret rangé dans le trousseau.
       *[other] { $count } secrets rangés dans le trousseau.
    }
transfer-backup = Copie de votre liste d'avant : { $file }
transfer-backup-failed = Rien n'a été importé : la copie de votre liste a échoué ({ $error }).

# Clés SSH du trousseau (étape 39)
err-stored-key = clé SSH du trousseau illisible : { $error }
vault-lock-for-key = La clé SSH de « { $name } » est dans le trousseau : saisissez votre mot de passe maître pour vous connecter.
ssh-key-missing = La clé SSH choisie pour « { $name } » n'est pas dans ce trousseau : ajoutez-la depuis la page Trousseau, puis choisissez-la dans l'hôte ou son dossier.
form-key-source = Origine de la clé
form-key-file = Un fichier de clé
form-key-locked = Clé du trousseau (trousseau fermé)
form-key-gone = Clé absente du trousseau
form-open-keychain = Ouvrir le trousseau pour voir ses clés
form-no-stored-key = Vous pouvez aussi ranger une clé dans le trousseau, depuis la page Trousseau : elle suivra vos exports.
form-stored-key-hint = La clé est lue dans le trousseau, qui doit être ouvert pour se connecter. Aucune passphrase n'est demandée.
ssh-keys-title = Clés SSH
ssh-keys-none = Aucune clé rangée. Une clé du trousseau peut servir à plusieurs hôtes et suit vos exports avec les secrets.
ssh-key-add = Ajouter une clé…
ssh-key-name = Nom de la clé
ssh-key-passphrase = Passphrase de la clé
ssh-key-add-hint = Le fichier d'origine n'est ni modifié ni supprimé. La passphrase sert une seule fois et n'est pas gardée : c'est le trousseau qui protège la clé.
ssh-key-save = Ranger dans le trousseau
ssh-key-reading = Lecture…
ssh-key-name-required = Donnez un nom à la clé.
ssh-key-name-taken = Une clé s'appelle déjà « { $name } ».
ssh-key-passphrase-required = Cette clé est protégée : saisissez sa passphrase.
ssh-key-already = Cette clé est déjà dans le trousseau, sous le nom « { $name } ».
ssh-key-added = Clé « { $name } » rangée dans le trousseau.
ssh-key-copied = Clé publique de « { $name } » copiée.
ssh-key-copy-public = Copier la clé publique
ssh-key-unused = Utilisée par aucun hôte
ssh-key-used-by = Utilisée par : { $names }
ssh-key-in-use = Cette clé sert encore à un hôte ou à un dossier : elle n'a pas été supprimée.
ssh-key-remove = Supprimer
ssh-key-remove-confirm = Supprimer pour de bon ?
transfer-missing-keys =
    { $count ->
        [one] { $count } hôte ou dossier utilise une clé du trousseau qui n'est pas dans ce fichier.
       *[other] { $count } hôtes ou dossiers utilisent une clé du trousseau qui n'est pas dans ce fichier.
    }

# Synchronisation (étape 40)
sync-backup-failed = Rien n'a changé : la copie de vos fichiers a échoué ({ $error }).
settings-section-sync = Synchronisation
sync-hint = Retrouvez vos hôtes, snippets, réglages et secrets sur toutes vos machines, par votre propre serveur roselet-sync. Le fichier est chiffré ici : le serveur ne peut pas le lire.
sync-needs-keychain = La synchronisation range ses accès dans le trousseau : créez-le d'abord.
sync-keychain-closed = Ouvrez le trousseau pour synchroniser : vos secrets en font partie.
sync-url = Adresse du serveur (https://…)
sync-token = Jeton de cette machine
sync-token-hint = Le jeton est affiché une seule fois par la commande « roselet-sync add » du serveur. Il en faut un par machine.
sync-connect = Se connecter
sync-waiting = Un instant…
sync-bad-url = Cette adresse n'est pas valide. Exemple : https://jarvis.exemple.ts.net
sync-not-encrypted = L'adresse doit commencer par https:// : en http, votre jeton passerait en clair sur le réseau.
sync-no-token = Collez le jeton de cette machine.
sync-code = Code de synchronisation
sync-new-code = Ce serveur est vide : cette machine est la première. Voici votre code de synchronisation, à saisir sur chacune de vos autres machines. Seul ce code est commun : chaque machine garde son propre mot de passe maître.
sync-code-warning = Gardez ce code en lieu sûr, ailleurs que sur le serveur. Si vous perdez à la fois ce code et toutes vos machines, personne ne pourra relire le fichier.
sync-code-kept = J'ai gardé ce code
sync-copy = Copier
sync-start = Synchroniser cette machine
sync-ask-code = Ce serveur garde déjà les données d'une autre machine. Saisissez le code de synchronisation affiché là-bas, dans Réglages › Synchronisation. Ce n'est pas un mot de passe : cette machine peut avoir d'autres hôtes et un autre mot de passe maître.
sync-check-code = Continuer
sync-bad-code = Ce code est incomplet ou contient une faute de frappe.
sync-preview = Voici ce que la première synchronisation va faire. Rien n'est supprimé.
sync-counts = { $here } à ajouter ici · { $there } à envoyer · { $both } en commun
sync-preview-aside =
    { $count ->
        [one] { $count } élément est différent des deux côtés : la version du serveur est prise, la vôtre est mise de côté et peut être reprise.
       *[other] { $count } éléments sont différents des deux côtés : la version du serveur est prise, les vôtres sont mises de côté et peuvent être reprises.
    }
sync-preview-renumber = Vos hôtes les plus anciens reçoivent un nouvel identifiant : fermez d'abord vos sessions et tunnels. La fenêtre peut se figer deux secondes.
sync-preview-copies = Votre liste d'hôtes et votre trousseau sont copiés avant, à côté des originaux (.bak).
sync-close-sessions = Fermez d'abord vos sessions, transferts et tunnels, puis recommencez.
sync-linked = Cette machine est reliée au serveur.
sync-state-running = Synchronisation en cours…
sync-state-ok = À jour. Les changements partent tout seuls, trousseau ouvert.
sync-state-never = Pas encore synchronisé depuis l'ouverture de Roselet.
sync-state-retry = En attente, nouvel essai automatique : { $error }
sync-state-stopped = Arrêtée : { $error }
sync-last = Dernière synchronisation : { $when }
sync-now = Synchroniser maintenant
sync-stopped = Synchronisation arrêtée : { $error }
sync-not-saved = Le trousseau n'a pas pu être enregistré : rien n'est perdu, un nouvel essai suivra.
sync-code-hint = À saisir sur une nouvelle machine, quel que soit son mot de passe maître. Pour afficher le code, retapez celui de cette machine-ci.
sync-show-code = Afficher le code
sync-stop = Ne plus synchroniser cette machine
sync-stop-warning = Vos hôtes et vos secrets restent ici et sur vos autres machines. Pensez à révoquer le jeton de cette machine sur le serveur, avec « roselet-sync revoke ».
sync-stopped-here = Cette machine n'est plus synchronisée.
sync-versions = Versions précédentes
sync-versions-hint = Le serveur garde les 20 dernières. Revenir à l'une d'elles s'applique à toutes vos machines ; la version actuelle reste dans la liste.
sync-versions-show = Voir les versions
sync-version = N° { $number } · { $when } · envoyée par { $machine }
sync-version-current = Version actuelle
sync-revert = Revenir à celle-ci
sync-revert-confirm = Confirmer pour toutes mes machines
sync-reverted = L'ancienne version est redevenue la plus récente.
sync-aside =
    { $count ->
        [one] Valeur mise de côté (1)
       *[other] Valeurs mises de côté ({ $count })
    }
sync-aside-hint = Deux machines ont changé la même chose : la première arrivée au serveur a été gardée. Voici vos valeurs, gardées dans ce trousseau seulement.
sync-aside-notice =
    { $count ->
        [one] Une autre machine avait changé la même chose : votre valeur est mise de côté dans Réglages › Synchronisation.
       *[other] Une autre machine avait changé les mêmes choses : { $count } de vos valeurs sont mises de côté dans Réglages › Synchronisation.
    }
sync-aside-take = Reprendre
sync-aside-drop = Effacer
sync-aside-taken = Valeur reprise : elle partira vers vos autres machines.
sync-aside-gone = « { $name } » n'existe plus : cette valeur ne peut pas être reprise.
sync-aside-unreadable = Cette valeur ne peut plus être reprise : elle ne correspond plus au format actuel.
sync-aside-empty = (vide)
sync-kind-host = Hôte « { $name } »
sync-kind-folder = Dossier « { $name } »
sync-kind-snippet = Snippet « { $name } »
sync-kind-host-secret = Secret de connexion de « { $name } »
sync-kind-action-secret = Secret d'action ou mot de passe de « { $name } »
sync-kind-ssh-key = Clé SSH « { $name } »
sync-kind-settings = Réglages
err-sync-unreachable = serveur injoignable ({ $error })
err-sync-refused = le serveur refuse le jeton de cette machine : il est faux ou a été révoqué.
err-sync-busy = le serveur est occupé.
err-sync-too-big = vos données dépassent la taille permise (16 Mo).
err-sync-not-roselet = cette adresse répond, mais ce n'est pas un serveur roselet-sync.
err-sync-failed = le serveur a un problème (code { $code }).
err-sync-wrong-code = ce code de synchronisation n'est pas celui des données de ce serveur. Reprenez celui affiché sur une machine déjà reliée.
err-sync-damaged = le fichier du serveur est abîmé ou a été modifié ({ $error }). Rien n'a changé ici.
err-sync-newer = une autre machine utilise une version plus récente de Roselet : mettez celle-ci à jour.
err-sync-went-back = le serveur propose la version { $found } alors que cette machine a déjà vu la { $seen }. Si vous avez restauré ou remplacé le serveur, arrêtez la synchronisation ici, puis reliez de nouveau cette machine.
err-sync-wrong-number = le serveur annonce la version { $announced }, mais le fichier est la version { $inside }. Rien n'a changé ici.
err-sync-version-gone = le serveur ne garde plus cette version.
err-sync-not-unique = un hôte a encore un ancien identifiant (fichier restauré ?). Arrêtez la synchronisation ici, puis reliez de nouveau cette machine.
err-sync-crowded = d'autres machines envoient en même temps.

# Coffre Bitwarden ou Vaultwarden (étape 44)
settings-section-bitwarden = Vaultwarden / Bitwarden
auth-bitwarden = coffre Bitwarden
bw-hint = Utiliser les mots de passe et les clés SSH de votre coffre pour vous connecter, sans les recopier dans Roselet. Le coffre est seulement lu, par « bw », l’outil officiel de Bitwarden.
bw-memory = Le mot de passe maître du coffre n’est jamais gardé. Les secrets lus restent en mémoire jusqu’à la fermeture du coffre ou au verrouillage de Roselet, et ne sont jamais écrits sur le disque par Roselet.
bw-missing = L’outil « bw » de Bitwarden n’a pas été trouvé sur cette machine.
bw-restart = Après l’installation, redémarrez Roselet s’il ne le trouve toujours pas.
bw-check = Vérifier
bw-checking = Lecture du compte…
bw-logged-out = « bw » n’est connecté à aucun compte. Dans un terminal, une seule fois, avec l’adresse de votre serveur (la première ligne est inutile pour bitwarden.com) :
bw-https = « bw » exige une adresse en https, même sur un réseau local.
bw-account = Compte : { $email } sur { $server }
bw-closed = Le coffre est fermé. Il s’ouvre aussi tout seul à la connexion d’un hôte qui en a besoin.
bw-opened = { $count ->
    [0] Le coffre est ouvert. Aucun identifiant ni clé SSH.
    [one] Le coffre est ouvert : { $count } identifiant ou clé SSH.
   *[other] Le coffre est ouvert : { $count } identifiants et clés SSH.
 }
bw-listing = Lecture des éléments du coffre…
bw-refresh = Actualiser
bw-close = Fermer le coffre
bw-open = Ouvrir le coffre
bw-open-title = Ouvrir le coffre Bitwarden
bw-open-hint = Pour lire vos identifiants et vos clés SSH.
bw-open-for-item = La connexion utilise « { $name } ».
bw-master = Mot de passe maître du coffre
bw-opening = Ouverture du coffre, cela prend quelques secondes…
bw-reading = Lecture du secret dans le coffre…
bw-offline = Le serveur du coffre n’a pas répondu : Roselet utilise la dernière copie gardée par « bw » sur cette machine.
err-bw-logged-out = « bw » n’est connecté à aucun compte : voir Réglages › Vaultwarden / Bitwarden.
err-bw-wrong-password = Mot de passe maître incorrect.
err-bw-locked = Le coffre a été fermé ou rouvert ailleurs, ce qui coupe l’accès de Roselet. Ouvrez-le de nouveau.
err-bw-not-found = Cet élément n’est plus dans le coffre : choisissez-en un autre dans l’hôte ou son dossier.
err-bw-reprompt = Cet élément demande le mot de passe maître à chaque lecture : Roselet ne l’utilise pas.
err-bw-empty = Cet élément ne contient pas le mot de passe ou la clé attendus.
err-bw-bad-key = La clé SSH de cet élément est illisible : { $error }
err-bw-timeout = « bw » n’a pas répondu à temps.
err-bw-invalid = Réponse de « bw » illisible. Une version plus récente est peut-être nécessaire.
err-bw-failed = « bw » a échoué : { $error }
form-error-bitwarden = Choisissez un élément du coffre.
form-bitwarden-hint = Le secret est lu dans le coffre à la connexion. Roselet ne garde que le nom et l’identifiant de l’élément. L’utilisateur reste celui de la section Général.
form-bitwarden-chosen = Élément choisi : { $name } ({ $kind })
form-bitwarden-search = Chercher dans le coffre
form-bitwarden-choose = Choisir
form-bitwarden-reprompt = demande le mot de passe maître à chaque fois, non utilisable
form-bitwarden-none = Aucun identifiant ni clé SSH à ce nom.
form-bitwarden-more = { $count ->
    [one] Encore { $count } : précisez la recherche.
   *[other] Encore { $count } : précisez la recherche.
 }
