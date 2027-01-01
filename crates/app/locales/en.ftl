# English translation of Roselet (Fluent format: https://projectfluent.org).
# Every key must also exist in fr.ftl, with the same variables ($name):
# the `i18n::tests` test checks it. English is the fallback language.

## Shared words

key-shift = Shift

## Pages (sidebar, palette, titles)

page-terminal = Terminal
page-hosts = Hosts
page-sftp = SFTP files
page-tunnels = Tunnels
page-snippets = Snippets
page-keychain = Keychain
page-settings = Settings

## Sidebar

nav-workspace = Workspace
nav-tools = Tools
nav-security = Security
vault-card-absent = No keychain
vault-card-absent-detail = Secrets are not saved
vault-card-locked = Keychain locked
vault-card-locked-detail = Master password required
vault-card-unlocked = Keychain unlocked
vault-card-secrets =
    { $count ->
        [0] No secrets
        [one] { $count } secret
       *[other] { $count } secrets
    } · Ctrl+{ key-shift }+L

## Settings

settings-subtitle = Changes apply immediately and are saved.
settings-section-appearance = Appearance
settings-section-terminal = Terminal
settings-section-security = Security
settings-section-transfer = Import and export
settings-section-updates = Updates
settings-language = Language
settings-language-hint = Interface language. "System" follows your computer's language.
settings-language-system = System ({ $lang })
settings-theme = Theme
settings-theme-hint = Applies immediately, open terminals included.
settings-theme-dark = Dark
settings-theme-light = Light
settings-terminal-hint = Font, size and cursor of every terminal.
settings-font = Font and size
settings-font-size = { $size } pt
settings-font-searching = Looking for installed fonts…
settings-font-measured = Measured cell: { $width } × { $height } px. An unreadable font falls back to { $default }.
settings-font-unreadable = Font "{ $family }" is unreadable: falling back to { $default }.
settings-cursor = Cursor shape
settings-cursor-block = Block
settings-cursor-beam = Bar
settings-cursor-underline = Underline
settings-cursor-hint = vim or tmux may change it while they run.
settings-button-bar = Button bar
settings-button-bar-hint = Below the terminal of hosts that have buttons (Ctrl { $shift } B).
settings-preview = Live preview
settings-preview-warn = [WARN] disk at 80%
settings-preview-error = [ERR] timed out
settings-palette = Terminal palette
settings-shortcuts = Keyboard shortcuts
shortcut-new-tab = New tab
shortcut-close-tab = Close tab
shortcut-next-tab = Next tab
shortcut-history = Previous or next page (also the side buttons of the mouse; keyboard: not in a terminal)
shortcut-copy = Copy selection
shortcut-paste = Paste
shortcut-lock = Lock the keychain
shortcut-button-bar = Show or hide the button bar
shortcut-split-right = Split right
shortcut-split-down = Split down
shortcut-close-pane = Close pane
shortcut-broadcast = Type in all panes
shortcut-snippets = Snippets window
settings-lock-never = Never
settings-auto-lock = Automatic lock
settings-auto-lock-hint = After this long without keyboard, click or scroll, the keychain locks itself.
settings-master = Master password
settings-master-hint = The keychain is re-encrypted with the new password.
settings-master-no-vault = No keychain: create one from the sidebar (Keychain).
settings-master-locked = Unlock the keychain to change its master password.
settings-master-current = Current master password
settings-master-new = New master password (at least 10 characters)
settings-master-confirm = Confirm
settings-master-change = Change master password
settings-master-wrong = Wrong current master password.
settings-master-changed = Master password changed (keychain re-encrypted).
settings-not-saved = Settings not saved: { $error }

## Common words

common-cancel = Cancel
common-show = Show
common-hide = Hide

## Keychain (page, creation, lock screen)

auto-lock-status =
    { $minutes ->
        [0] Automatic lock disabled
        [60] Automatic lock after 1 h of inactivity
       *[other] Automatic lock after { $minutes } min of inactivity
    }
keychain-subtitle = Passwords, passphrases and SSH keys encrypted locally (age, scrypt), protected by your master password.
keychain-absent = No keychain
keychain-absent-detail = Create a keychain so you no longer retype your passwords and passphrases. Without it, they are asked at every connection.
keychain-locked-detail = Saved secrets stay encrypted while the keychain is locked.
keychain-lock-now = Lock now (Ctrl+{ key-shift }+L)
keychain-secret-count =
    { $count ->
        [0] No secrets
        [one] { $count } secret
       *[other] { $count } secrets
    }
keychain-saved-secrets = Saved secrets
keychain-kind-passphrase = key passphrase
keychain-kind-action = action secret "{ $expect }"
keychain-kind-password = password
keychain-forget = Forget
keychain-no-secret = No saved secrets: tick "Save in the keychain" when a password or passphrase is asked at connection time.
vault-create-title = Create the keychain
vault-create-hint = The keychain encrypts your passwords and passphrases with a master password (at least { $min } characters). It can NOT be recovered if you forget it.
vault-create = Create
vault-creating = Creating…
vault-created = Keychain created. Tick "Save in the keychain" at your next connection to keep a password in it.
vault-not-saved = Keychain not saved: { $error }
vault-unlock = Unlock
vault-unlocking = Unlocking…
vault-lock-prompt = Enter your master password to continue.
vault-skip = Continue without the keychain
vault-local-only = Your secrets are encrypted on this device (age, scrypt).
common-ok = OK
common-delete = Delete
# Quoted text (host name, file name…).
quoted = "{ $text }"

## Elapsed time

time-just-now = just now
time-minutes-ago = { $n } min ago
time-hours-ago = { $n } h ago
time-days-ago = { $n } d ago

## Hosts page

home-no-group = No folder
home-summary =
    { $hosts ->
        [one] { $hosts } host
       *[other] { $hosts } hosts
    } · { $groups ->
        [one] { $groups } folder
       *[other] { $groups } folders
    } · { $online } online now
home-import-ssh-config = Import ~/.ssh/config
home-new-host = + New host
home-search = Search a host, a tag, an address…
home-filter-all = All
home-filter-online = Online
home-store-unreadable = Unreadable host list, nothing will be written: { $error }
home-empty = No hosts
home-empty-hint = Add a host to find and start your SSH connections in one click.
home-add-first = Add your first host
home-no-result = No results
home-no-result-hint = No host matches this search or filter.
home-show-all = Show all
auth-password = password
auth-key = SSH key
auth-agent = SSH agent
home-session-open = Session open
home-connected-ago = Connected { $ago }
home-never-connected = Never connected
home-add-host = + Add a host
home-import-banner =
    { $count ->
        [one] { $count } host found in ~/.ssh/config
       *[other] { $count } hosts found in ~/.ssh/config
    }
home-import-banner-hint = Import them in one click: address, port, user and key are kept.
home-import = Import
menu-connect = Connect
menu-open-sftp = Open SFTP
menu-edit = Edit
menu-duplicate = Duplicate
menu-forget-secret = Forget the saved secret

## Dialogs: secret, deletion, overwrite, host key

secret-password = Password
secret-passphrase-title = Key passphrase
secret-passphrase = Passphrase
secret-remember = Remember for this session
secret-save-to-vault = Save in the keychain
secret-vault-needed = Create or unlock the keychain (sidebar) to save this secret.
delete-this-host = this host
delete-title = Delete "{ $name }"?
delete-hint = The host will be removed from the list. This cannot be undone.
delete-jump-warning = This host is a jump host for { $hosts }: they will not be able to connect until another jump host is chosen.
overwrite-on-server = on the server ({ $dir })
overwrite-on-computer = on this computer ({ $dir })
overwrite-one-title = Replace the item?
overwrite-one = "{ $name }" already exists { $place }. A file will be replaced; a folder will be merged (its files with the same name replaced).
overwrite-and-others = and { $count } more
overwrite-many-title = Replace { $count } items?
overwrite-many = { $names } already exist { $place }. Files will be replaced; folders merged.
overwrite-replace = Replace
hostkey-fingerprint = FINGERPRINT · { $kind }
hostkey-unknown-title = First connection to this server
hostkey-unknown = { $host } has never been approved. Check this fingerprint with the server's administrator before you continue.
hostkey-other-type = Warning: this host is already known with ANOTHER key type. Check the fingerprint all the more carefully.
hostkey-trust-and-connect = Trust and connect
hostkey-changed-title = The server's fingerprint has changed
hostkey-changed = { $name } ({ $address }) presents a key that differs from the recorded one. This happens after a server reinstall, but it can also mean your connection is being intercepted (man-in-the-middle attack).
hostkey-recorded = RECORDED
hostkey-received = RECEIVED NOW
hostkey-doubt = If in doubt, check this fingerprint with the server's administrator.
hostkey-retype = To trust the new key, retype the host name "{ $name }":
hostkey-trust-new = Trust the new key
hostkey-cancel-connection = Cancel the connection
hostkey-blocked = The connection is blocked until you choose.

## Command palette

key-escape = Esc
palette-filter-all = All
palette-filter-actions = Actions
palette-group = folder { $group }
palette-via = via { $jump }
palette-connect = Connect
palette-open-tab = open tab
palette-go-terminal = Go to terminal "{ $title }"
palette-go-tab = Go to "{ $title }"
palette-new-host = New host
palette-new-snippet = New snippet
palette-new-tunnel = New tunnel
palette-page = { $name } page
palette-open-sftp = Open SFTP on { $host }
palette-run-in = Run in { $title }
palette-open = Open
palette-search = Search a host, an action, a snippet…
palette-help = ↑ ↓ navigate      ↵ open      Tab switch filter      { key-escape } close
palette-snippets-to = to { $title }
palette-snippets-no-session = no connected session: Enter opens the snippet in its page
palette-snippets-help = ↑ ↓ choose      ↵ send      { key-escape } close
palette-snippets-manage = Manage snippets
palette-snippets-search = Search a snippet…
common-save = Save

## Host form

form-error-name = The name is required.
form-error-address = The address is required.
form-error-address-space = The address must not contain spaces.
form-error-port = Port between 1 and 65535.
form-error-user = The user is required.
form-error-user-space = The user must not contain spaces.
form-error-key-path = The key path is required.
form-error-key-missing = Key file not found.
form-old-key-in = Old key in { $file }. If the change is legitimate:
form-old-fingerprint-differs = The fingerprint approved before the Roselet update is different. If the change is legitimate, delete the host and create it again.
form-test-with-jump = With a jump host, the key is read and confirmed at the first connection.
form-choose-key = Choose a private key
form-edit-title = Edit host
form-subtitle = Passwords and passphrases are encrypted in the keychain, never stored in plain text.
form-to-fix = to fix
form-section-general = General
form-section-auth = Authentication
form-section-host-key = Server key
form-testing = Testing…
form-test = Test connection
form-name = Name
form-name-placeholder = Web server
form-group = Folder
form-group-placeholder = Customer/Site
form-address = Address (host, IP or alias)
form-address-placeholder = example.com or 192.168.1.10
form-port = Port
form-protocol = Protocol
form-protocol-serial = Serial
form-serial-port = Serial port
form-serial-port-placeholder = /dev/ttyUSB0 or COM3
form-serial-detected = Detected ports
form-serial-no-ports = No port detected: type its name.
form-serial-refresh = Refresh
form-serial-baud = Speed (baud)
form-serial-data-bits = Data bits
form-serial-stop-bits = Stop bits
form-serial-parity = Parity
form-serial-parity-none = None
form-serial-parity-odd = Odd
form-serial-parity-even = Even
form-serial-flow = Flow control
form-serial-flow-none = None
form-telnet-warning = Telnet is NOT encrypted: everything typed or shown, passwords included, crosses the network in clear text. No host key, SFTP, tunnels or jump host. Keep it for a trusted network or a device that does not speak SSH.
form-user = User
form-tags = Tags
form-tags-placeholder = prod, api (comma-separated)
form-tags-hint = The "prod", "dev", "staging"… tags get a colour on the host card.
form-jump = Jump host (ProxyJump)
form-jump-none = None (direct connection)
form-auth-key = SSH key
form-auth-agent = SSH agent
form-auth-password-hint = The password is asked when connecting, or read from the unlocked keychain. It is never written to the host list.
form-auth-key-hint = The passphrase, if any, is asked when connecting, or read from the unlocked keychain.
form-auth-agent-hint = The SSH agent's keys (SSH_AUTH_SOCK) are tried one by one; no secret is asked.
form-auth-agent-hint-windows = The SSH agent's keys are tried one by one; no secret is asked. Agent looked up: SSH_AUTH_SOCK, then the "OpenSSH Authentication Agent" service, then Pageant.
form-private-key = Private key
form-browse = Browse…
form-key-idle = The server key is checked at every connection (known_hosts); a first connection asks for confirmation. "Test" shows it right now.
form-key-running = Connecting to the server…
form-key-unknown = Server reachable, key never approved. Check the fingerprint with the administrator before trusting it:
form-key-other-type = Warning: this host is already known with ANOTHER key type.
form-trust-key = Trust this key
form-key-verified = Server reachable, key known and verified.
form-key-changed = THE SERVER KEY HAS CHANGED. Connection blocked: this may be an attack (interception). Do not continue without checking with the administrator.
form-key-received = Received key:

## Tunnels

tunnels-subtitle = Local (-L) and remote (-R) port forwarding. Turn them on in one click; they listen on 127.0.0.1 unless you choose otherwise.
tunnels-new = + New tunnel
tunnels-empty = No tunnels
tunnels-empty-hint = A local tunnel (-L) makes a server service reachable on your computer; a remote tunnel (-R) does the opposite.
tunnels-empty-no-host = Add a host first: every tunnel goes through a saved host.
tunnel-error-no-host = choose a host
tunnel-error-port = { $what }: number between { $min } and 65535
tunnel-listen-port = listening port
tunnel-dest-port = destination port
tunnel-copy-name = { $name } (copy)
tunnel-stopped = Stopped
tunnel-starting = Starting…
tunnel-running = Active · { $duration }
tunnel-kind-local = Local  -L
tunnel-kind-remote = Remote  -R
tunnel-network = network
tunnel-preview = Preview · { $name }
tunnel-ssh-server = SSH server · { $address }
tunnel-your-computer = Your computer
tunnel-encrypted = encrypted SSH tunnel
tunnel-server-network = server network
tunnel-listening = listening { $bind }
tunnel-client = Roselet client
tunnel-local-network = this computer's network
tunnel-explain-local = Every connection to { $bind } on this computer is forwarded to { $dest } through { $host }.
tunnel-explain-remote = Every connection to { $bind } on { $host } comes back to { $dest }, as seen from this computer.
tunnel-traffic =
    Actually listening on { $bound } · traffic ↑ { $up } ↓ { $down } · { $open ->
        [one] { $open } open connection
       *[other] { $open } open connections
    } · { $total } in total
tunnel-last-error = Last connection failed: { $error }
tunnel-exposed-warning = Warning: listening on { $address } — other machines on the network can use this tunnel.
tunnel-stop-to-edit = Stop the tunnel to edit or delete it.
tunnel-choose-host = Choose a host
tunnel-listen-local = Listening port on this computer
tunnel-dest-from-server = Destination (as seen from the server)
tunnel-listen-remote = Listening port on the server
tunnel-dest-from-local = Destination (as seen from this computer)
tunnel-edit-title = Edit tunnel
tunnel-host = Host (SSH server)
tunnel-name = Name (optional)
tunnel-name-placeholder = Database
tunnel-port-placeholder = 8080 (0 = automatic)
tunnel-exposed = Reachable from the network (listening on { $address })
tunnel-exposed-hint = Other machines on the network will be able to use this tunnel. Only tick this if you know why.

## SFTP files

sftp-subtitle = Upload and download files between this computer and the server; the interface stays usable during a transfer.
sftp-nothing-selected = Nothing selected
sftp-whole-folder = { $name }/ · whole folder
sftp-selection =
    { $count } items{ $folders ->
        [0] {""}
        [one] {" "}including { $folders } folder
       *[other] {" "}including { $folders } folders
    } · { $size }
sftp-items = { $count } items
sftp-transferred = "{ $name }" transferred ({ $summary })
sftp-transfer-error = "{ $name }": { $error }
sftp-this-computer = This computer
sftp-connecting = connecting…
sftp-disconnected = disconnected
sftp-closed = closed
sftp-upload = Upload →
sftp-download = ← Download
sftp-in-progress = 1 in progress
sftp-done-count = { $count } done
sftp-failed-count =
    { $count ->
        [one] { $count } failure
       *[other] { $count } failures
    }
sftp-transfers = Transfers
sftp-remaining = { $time } left
sftp-current-file = { $name } · file { $index }/{ $count }: { $current }
sftp-progress = { $percent }% · { $speed }/s{ $eta }
sftp-finished = Done · { $summary }
sftp-no-transfer = No transfers yet: select files or folders (Ctrl+click, { key-shift }+click for several), then "Upload →" or "← Download".
sftp-parent = ↑ Parent
sftp-refresh = Refresh
sftp-path = Path
sftp-col-name = NAME
sftp-col-size = SIZE
sftp-col-modified = MODIFIED
sftp-col-permissions = PERMISSIONS
sftp-file-count =
    { $count ->
        [one] { $count } file
       *[other] { $count } files
    }
sftp-skipped-count = { $count } skipped

## Snippets

snippet-error-name = Give the snippet a name.
snippet-error-command = The command is empty.
snippet-deleted =
    { $hosts ->
        [0] Snippet "{ $name }" deleted.
        [one] Snippet "{ $name }" deleted and removed from the button bar of { $hosts } host.
       *[other] Snippet "{ $name }" deleted and removed from the button bars of { $hosts } hosts.
    }
snippet-saved = Snippet "{ $name }" saved.
snippet-no-session = No connected session: nothing was sent.
snippet-sent =
    { $count ->
        [one] Snippet sent to { $count } session.
       *[other] Snippet sent to { $count } sessions.
    }
snippets-subtitle = Your reusable commands, typed into one or several open sessions.
snippets-new = + New snippet
snippets-empty = No snippets
snippets-empty-hint = Save a command (df -h, docker compose up -d…) to type it into your sessions in one click.
snippets-search = Search a snippet…
snippets-choose = Choose a snippet or create one.
snippets-no-open-session = No open session: connect to a host first.
snippets-choose-session = Choose at least one session.
snippets-one-session = 1 session
snippets-many-sessions = { $count } sessions · confirmation before sending
snippets-run = Run
snippets-run-in = Run in { $count } sessions
snippets-name = Snippet name
snippets-command = Command
snippets-press-enter = Press Enter after sending
snippets-run-in-label = Run in
snippets-confirm-title = Run in { $count } sessions?

## Application shell (app.rs)

app-no-home = home folder not found: hosts cannot be saved
app-data-imported = Your SSHRUST data was copied to Roselet. The old folder was not changed: { $folder }
app-data-not-imported = Your SSHRUST data could not be copied to Roselet ({ $error }). The old folder is used this time; Roselet will try again at the next start.
app-jump-in-progress = A connection through a jump host is already in progress.
app-old-key-read-only = The old key is in { $file }: Roselet does not modify this file. The new key will be saved in Roselet and will be trusted for this host. To clean up OpenSSH as well:
app-approved-before-update = approved before the update
app-legacy-fingerprint-differs = The fingerprint approved before the Roselet update (hosts.toml) is different.
app-new-key-not-saved = "{ $name }": the new key could not be saved; connection still blocked.
app-host-duplicated = Host duplicated.
app-host-saved = "{ $name }" saved.
app-jump-loop = This jump host already goes through this host (loop).
app-import-no-file = No { $file } file: nothing to import.
app-import-unresolved-jumps = ProxyJump not imported (set it in the form): { $hosts }.
app-imported =
    { $added ->
        [0] No hosts imported
        [one] 1 host imported
       *[other] { $added } hosts imported
    } from ~/.ssh/config ({ $found } found). Test the connection of each one to approve its fingerprint.
app-lock-needs-vault = Create a keychain first (sidebar) to be able to lock.
app-no-session = No open session
app-no-session-hint = Choose a host and open a terminal (double-click or Enter).
app-no-sftp = No file transfer open
app-no-sftp-hint = Open SFTP from a host card or from a session.
app-see-hosts = See hosts
app-search-history = Search the scrollback
app-session-ended = ended ({ $code })
app-session-lost = connection lost
app-session-error = error
app-sftp-failed = SFTP connection failed
app-reconnect = Reconnect
app-close = Close
app-connection-lost = Connection lost
app-connection-failed = Connection failed
app-retry-in = Retrying in { $seconds } s (attempt { $attempt } of 3)
app-browser-error = Could not open the browser: { $error }
app-browser-failed = Could not open the browser.

## Status bar

status-hosts = ↑↓ select · Enter connect · Del delete · right-click: menu
status-settings = Settings are saved immediately
status-keychain = Secrets are never displayed
status-snippets = A snippet is typed as is, without control sequences; several sessions = confirmation
status-tunnels =
    { $count ->
        [0] No active tunnels
        [one] 1 active tunnel
       *[other] { $count } active tunnels
    }
status-sessions =
    { $count ->
        [0] no sessions
        [one] 1 session
       *[other] { $count } sessions
    }
status-no-vault = no keychain
status-vault-locked = keychain locked
status-vault-unlocked = keychain unlocked

## Tabs, jump hosts, tunnel link

tab-reconnected = reconnected
tab-reconnecting = reconnecting
tab-exited = session ended, exit code: { $code }
tab-error = error: { $error }
tunnel-link-lost = connection lost: { $reason }
tunnel-link-server-closed = the server closed the connection ({ $reason })
tunnel-link-closed = connection closed
chain-checking-key = Checking the host key of "{ $name }"…
chain-no-config-dir = configuration folder not found
chain-jump-removed = "{ $name }": a jump host was deleted during the connection.
chain-direct-refused = "{ $name }" goes through a jump host: connection interrupted, try again.

## Updates

update-title = Updates
update-current = Installed version: { $version }
update-check-now = Check now
update-auto = Check at startup
update-auto-hint = At most once a day; contacts api.github.com, nothing else is sent.
update-idle = Not checked since launch.
update-checking = Checking…
update-up-to-date = Roselet is up to date.
update-failed = Failed: { $error }
update-available = Roselet { $version } is available
update-signature-checked-first = the signature is verified before anything is installed.
update-install = Download and install
update-notes = Release notes
update-no-package = No signed package for this system: install it manually from the release page.
update-open-page = Open the release page
update-downloading = Downloading Roselet { $version }…
update-progress = { $percent } % · { $done } of { $total } · then signature check
update-verified = Roselet { $version }: signature verified
update-installed = The new version is installed.
update-restart = Restart Roselet
update-dmg-opened = Disk image opened ({ $file }): drag Roselet into Applications, then relaunch it.
update-deb-saved = Package saved in { $file }. Install it from a terminal:
update-card-title = Version { $version } available
update-card-downloading = Downloading…
update-card-ready = Ready to finish
update-card-see-settings = See in Settings
update-check-interrupted = check interrupted
update-install-interrupted = installation interrupted
update-restart-failed = could not restart ({ $error }): restart Roselet yourself
update-bad-json = unreadable response from GitHub: { $error }
update-http-status = the server answered { $code }
update-rate-limited = GitHub limits requests without an account (60 per hour from your address): try again in { $minutes } min
update-too-large = response too large
update-connection-failed = connection failed ({ $error })
update-bad-public-key = invalid public key
update-unreadable-signature = unreadable signature: file rejected
update-invalid-signature = invalid signature: file rejected
update-signature-other-file = the signature does not match this file: rejected
update-download-interrupted = download interrupted ({ $error })
update-no-appimage = AppImage not found
update-installer-failed = could not launch the installer: { $error }
update-dmg-failed = could not open the disk image: { $error }
update-write-failed = writing { $file }: { $error }
update-replace-failed = replacing { $file }: { $error }

## SSH core errors (errors.rs)

err-connect = cannot connect to { $addr }: { $error }
err-host-key-mismatch = unexpected host fingerprint: expected { $expected }, received { $actual }
err-unknown-host-key = unknown host key for { $host }:{ $port } ({ $key_type }, { $fingerprint })
err-unknown-host-key-other-types = ; the host is known with another key type
err-host-key-changed = the host key of { $host }:{ $port } has CHANGED (received { $fingerprint }, another key is recorded in { $file }): connection blocked
err-known-hosts = unreadable host key file { $file }: { $error }
err-auth-rejected = authentication rejected for "{ $user }" ({ $method })
err-method-password = password
err-method-public-key = public key
err-method-agent = SSH agent
err-key-needs-passphrase = the key { $file } is protected by a passphrase
err-wrong-passphrase = wrong passphrase for the key { $file }
err-key-load = cannot load the key { $file }: { $error }
err-tunnel-bind = cannot listen on { $addr }: { $error }
err-tunnel-refused = the server refuses to listen on { $address }:{ $port } (forwarding prohibited or port already in use)
err-tunnel-bind-address = invalid tunnel: the listening address must be an IP address (e.g. 127.0.0.1)
err-tunnel-name = invalid tunnel: the name is too long or contains control characters
err-tunnel-dest-port = invalid tunnel: the destination port must be between 1 and 65535
err-tunnel-dest-host = invalid tunnel: the destination host is empty or contains spaces
err-sftp = SFTP: { $error }
err-sftp-in-file = SFTP: "{ $file }": { $error }
err-sftp-not-found = no such file or folder
err-sftp-permission = permission denied
err-sftp-no-space = no disk space left on the server
err-sftp-timeout = the SFTP server is not responding
err-sftp-failed = failed: { $error }
err-local-io = local file { $file }: { $error }
err-cancelled = transfer cancelled
err-channel-refused = the server refused { $request }
err-request-pty = the terminal (PTY)
err-request-shell = the shell
err-request-sftp = the SFTP service
err-agent = SSH agent: { $error }
err-agent-no-env = no SSH agent (SSH_AUTH_SOCK is not set)
err-agent-no-socket = SSH agent socket not found
err-agent-unreachable = SSH agent unreachable ({ $pipe }): { $error }
err-agent-not-running = no SSH agent: start the "OpenSSH Authentication Agent" service (ssh-agent) or Pageant
err-agent-unsupported = the SSH agent is not supported on this system
err-agent-empty = the SSH agent holds no keys
err-timeout = timed out connecting to { $addr }
err-serial = serial port { $port }: { $error }
err-serial-missing = serial port { $port } does not exist (device unplugged or wrong name)
err-serial-busy = serial port { $port } is busy or unavailable (is another program using it?): { $error }
err-serial-denied = access denied to serial port { $port }: { $error }. On Linux, add your account to the “dialout” group, then log in again.
err-jump = jump host "{ $jump }": { $error }
err-jump-refused = the jump host { $jump } could not reach { $target }: { $reason }
err-refusal-prohibited = forwarding is prohibited (AllowTcpForwarding)
err-refusal-unreachable = destination unreachable
err-refusal-local-unreachable = destination unreachable from this computer ({ $error })
err-forward = { $host }:{ $port }: { $reason }
err-ssh = SSH error: { $error }
err-close-exited = session ended
err-close-lost = connection lost: { $reason }
err-close-server = connection closed by the server
err-close-server-message = connection closed by the server: { $message }
err-lost-keepalive = the server stopped responding (keepalive)
err-lost-inactivity = prolonged inactivity
err-lost-network = network error ({ $error })
err-lost-device = serial port interrupted: cable or adapter unplugged? ({ $error })
err-lost-cut = the connection was cut
err-lost-interrupted = connection interrupted

## Hosts file and jump host errors

err-store-io = cannot read or write { $file }: { $error }
err-store-parse = unreadable hosts file ({ $file }): { $error }
err-store-encode = cannot encode the hosts: { $error }
err-store-version = unsupported hosts file format (version { $version })
err-jump-missing = the jump host of "{ $name }" no longer exists (host deleted): choose another one
err-jump-loop = the jump hosts of "{ $name }" form a loop
err-jump-too-long = more than { $max } jump hosts for "{ $name }"
err-import = cannot read { $file }: { $error }

## Keychain errors

err-vault-exists = a keychain already exists ({ $file })
err-vault-not-found = no keychain ({ $file })
err-vault-wrong-password = wrong master password
err-vault-corrupted = keychain damaged or modified: { $error }
err-vault-too-costly = not opened: this file asks for far more computation than Roselet files do
err-vault-version = unsupported keychain format (version { $version })
err-vault-io = cannot read or write the keychain { $file }: { $error }
err-vault-encrypt = encryption failed: { $error }
err-master-too-short = At least { $min } characters.
err-master-mismatch = The two entries do not match.

## Keyword highlighting (Settings › Highlighting, host form)

settings-section-highlighting = Highlighting
settings-hl-presets = Network presets
settings-hl-presets-hint = Color the states, addresses and interfaces of network devices and servers. Only the display changes, never what the server sends.
settings-hl-rules = Personal rules
settings-hl-rules-hint = For every session, after the host's own rules and before the presets. The first rule that colors a word wins.
form-section-highlighting = Highlighting
form-highlighting-hint = Rules for this host only, before personal rules and presets (Settings › Highlighting). Saved with the host.
form-section-buttons = Buttons
form-buttons-hint = Snippets shown as buttons below this host’s terminal; a click sends the command to the displayed session. Saved with the host.
buttons-edit = Edit
buttons-more = More buttons from the bar
buttons-none = No buttons: the bar is not shown for this host.
buttons-no-snippets = No saved snippets: create them first on the Snippets page.
buttons-full = { $max } buttons at most.
buttons-all-used = Every snippet is already in the bar.
buttons-add = Add a button…
hl-preset-warning = Warnings
hl-preset-negative = Negative states, errors
hl-preset-positive = Positive states
hl-preset-ipv4 = IPv4 addresses
hl-preset-ipv6 = IPv6 addresses
hl-preset-mac = MAC addresses
hl-preset-interface = Interface names
hl-color-red = Red
hl-color-green = Green
hl-color-yellow = Yellow
hl-color-blue = Blue
hl-color-magenta = Magenta
hl-color-cyan = Cyan
hl-kind-word = Word
hl-kind-regex = Regex
hl-no-rules = No rules.
hl-pattern-placeholder = Word or regex to color
hl-add = Add
hl-regex-hint = Regular expression: case is ignored unless it contains an uppercase letter; \b marks a word boundary; ^ and $ do not mark the start and end of a line.
hl-error-empty = Type a word or a regex.
hl-error-too-long = At most { $max } characters.
hl-error-invalid = Invalid regex: { $detail }
hl-error-too-many = At most { $max } rules.

## Post-quantum key exchange (status bar)

status-post-quantum = Post-quantum
status-not-post-quantum = Not post-quantum

log-full-screen = [full-screen application (vim, htop…): not logged]
log-lost = [{ $count } bytes lost: the disk could not keep up]
log-failed = Cannot write the session log: { $error }
log-pill = Log
log-warning = The log holds, in clear text, everything the server displays, including any secret shown (password, key, token). On Linux and macOS only you can read the files (0600); they are not encrypted.
form-section-logging = Session log
form-logging-hint = Writes the output of this host’s terminal sessions to a text file, without colours. Applies from the next connection.
form-logging-switch = Log this host’s sessions
form-logging-all = Every session is already logged (Settings › Session logs).
form-logging-where = Folder, file names and rotation: Settings › Session logs.
settings-section-logging = Session logs
settings-log-hint = Output of terminal sessions as plain text, without ANSI sequences; full-screen applications are not logged. Applies from the next connection.
settings-log-all = Log every session
settings-log-per-host = Otherwise only the sessions of hosts that ask for it (host form › Session log) are logged.
settings-log-folder = Folder
settings-log-choose = Choose…
settings-log-default = Default
settings-log-name = File names
settings-log-name-hint = Variables: { $variables }. Example: { $example }
settings-log-timestamps = Timestamp each line
settings-log-rotation = New file after
settings-log-size = { $size } MB
settings-log-rotation-hint = Output then goes to name.2.log, name.3.log… No file is ever deleted.
panes-split = Split
panes-close = Close pane
panes-max = { $max } panes at most.
panes-empty = Empty pane
panes-empty-hint = Click a tab or drag it here.
panes-broadcast = Shared typing
panes-broadcast-on = Typing goes to all { $count } panes
panes-broadcast-stop = Stop
panes-broadcast-needs-two = Shared typing needs at least two panes.

## Nested folders and inherited settings (step 22)
home-folder-settings = Folder settings
app-folder-saved = Folder "{ $name }" saved.
form-folder-title = Folder settings "{ $path }"
form-folder-subtitle = Values used by the hosts and subfolders; an empty field passes on the parent folder’s value.
form-folder-hint = A host’s own value always wins over its folder’s. Subfolder: "Customer/Site" in the host’s Folder field.
form-inherited = inherited: { $value }
form-color = Marker colour
form-color-none = None
form-color-inherited = The folder’s ({ $color })
form-color-hint = Tab frame and bar on the host card, for example red for production.
form-jump-inherited = The folder’s ({ $name })
form-auth-inherit = Folder
form-auth-inherit-hint = Folder method: { $method }. If no folder sets one: password.
form-folder-highlighting-hint = Rules applied to the folder’s hosts, after their own rules and before custom rules and presets.
form-folder-buttons-hint = Button bar of the folder’s hosts that have none.
form-buttons-inherited =
    { $count ->
        [one] Empty bar: the folder’s is shown ({ $count } button).
       *[other] Empty bar: the folder’s is shown ({ $count } buttons).
    }
form-folder-logging-switch = Log the sessions of this folder’s hosts
form-logging-inherited = Already logged by a parent folder.

## Logon actions (step 23)

form-section-actions = Actions
form-actions-hint = Once the session is open, each action waits for a text shown by the server, then sends a command or a keychain secret, in order. A text not seen within its delay stops the chain.
form-folder-actions-hint = Logon actions of the hosts in this folder that have none.
form-actions-inherited =
    { $count ->
        [one] No action of its own: the folder's runs ({ $count } action).
       *[other] No action of its own: the folder's run ({ $count } actions).
    }
logon-none = No logon action.
logon-waits = wait for "{ $expect }" ({ $kind }, { $secs } s)
logon-sends-secret = keychain secret
logon-wait-for = Wait for
logon-then-send = Then send
logon-timeout = Delay
logon-seconds = seconds
logon-command = Command
logon-secret = Secret
logon-expect-placeholder = Text shown, for example Password: or #
logon-send-placeholder = Command, for example terminal length 0
logon-secret-hint = Asked for at the first connection, then taken from the keychain if saved there. Never written to hosts.toml.
logon-add = Add action
logon-regex-hint = Regular expression searched in the text shown since the last send: ^ and $ mark its start and end (a prompt at the end of the text: [>#]\s*$).
logon-error-empty = Enter the text to wait for.
logon-error-long = Text too long ({ $max } characters at most).
logon-error-regex = Invalid expression: { $error }
logon-error-too-many = { $max } actions at most.
logon-error-send = Enter the command to send, or choose "Secret".
logon-error-timeout = Delay in seconds, from 1 to { $max }.
logon-pill = Actions { $current }/{ $total }
logon-stop = Stop
logon-stopped = Logon actions stopped.
logon-timed-out = Action { $index }: "{ $expect }" not seen after { $secs } s, actions stopped.
logon-invalid = Action { $index }: invalid expected text ({ $error }), actions stopped.
logon-no-secret = Action { $index }: no secret given, actions stopped.
secret-action-title = Secret for "{ $expect }"
secret-action = Action secret

# Telnet (step 24)
telnet-unencrypted = Telnet · unencrypted
transport-ssh-only = “{ $name }” is not an SSH host: SFTP and tunnels need SSH.
serial-pill = Serial · { $line }
secret-telnet-cleartext = Telnet: this secret will cross the network IN CLEAR TEXT. It is neither remembered nor saved in the keychain; it will be asked again at each connection.
# Server passwords on demand (step 25)
form-section-passwords = Passwords
form-passwords-hint = Passwords typed INSIDE the session when needed (sudo, su, enable…), never without an action from you: Ctrl+Shift+P, the header's "Password" button, the palette, or a click on the proposal when a prompt shows up. They are kept in the keychain.
form-folder-passwords-hint = Passwords for the folder's hosts that have none.
form-passwords-inherited =
    { $count ->
        [0] No password of its own.
        [one] No password of its own: the folder's is offered ({ $count } password).
       *[other] No password of its own: the folder's are offered ({ $count } passwords).
    }
form-passwords-telnet = Telnet: a password typed here crosses the network IN CLEAR TEXT. It is never taken from the keychain: it is asked at each use.
passwords-error-too-many = { $max } passwords at most.
passwords-error-name = Give the password a name (for example "sudo").
passwords-secret-pending = will be saved in the keychain
passwords-secret-stored = in the keychain
passwords-secret-asked = asked at first use
passwords-usual-prompts = usual prompts
passwords-own-prompt = prompt "{ $prompt }"
passwords-none = No password.
passwords-name-placeholder = sudo
passwords-prompt-placeholder = empty = usual prompts ([sudo] password for…, Password:)
passwords-secret-placeholder = empty = asked at first use
passwords-name = Name
passwords-prompt = Prompt
passwords-secret = Password
passwords-enter = Press Enter after
passwords-add = Add
passwords-hint = The password is never shown nor written in clear text: it goes to the keychain (if it is locked, it will be asked at first use).
passwords-vault-closed = Keychain locked: the passwords you entered were not saved; they will be asked at first use.
passwords-type = Password
passwords-bar = The server asks for a password.
passwords-bar-type = Type "{ $name }" (Ctrl+Shift+P)
passwords-bar-other = Other…
passwords-bar-dismiss = Ignore
palette-filter-passwords = Passwords
palette-type-password = Type the password "{ $name }"
secret-session-password-title = Password "{ $name }"
secret-session-password = Password to type in the session
secret-docker-sudo-title = Use sudo for Docker?
secret-docker-sudo = sudo password
secret-docker-sudo-info = Docker refuses this user. Roselet can run Docker with sudo: the password goes to sudo on the server, never to the plugin, and is kept for this connection only. Root access. Cancel = Docker without sudo.
secret-files-sudo-title = Use sudo for the files of this stack?
secret-files-sudo-info = The folder of this stack is reserved to root. Roselet can open it with sudo: the password goes to sudo on the server, never to the plugin, and is kept for this connection only. Root access. Cancel = the file stays closed.
secret-docker-sudo-retry = Password refused by sudo.
secret-docker-sudo-saved = Use "{ $name }"
keychain-kind-session-password = password "{ $name }"
settings-password-prompts = Offer saved passwords
settings-password-prompts-hint = When a password prompt shows up, a bar offers to type the host's one. Nothing is ever sent without a click.

## Plugins (step 27a)
nav-plugins = Plugins
settings-section-plugins = Plugins
status-plugin = Plugin “{ $name }” · unofficial · sees no Roselet secret
palette-plugin-section = { $name }
palette-plugin-detail = Plugin { $plugin }
plugin-permission-hosts-read = Read the host list (names, addresses, users; never a secret)
plugin-permission-storage = Keep its own data (1 MiB at most)
plugin-editor-position = Line { $line }, column { $column } · { $lines ->
        [one] { $lines } line
       *[other] { $lines } lines
    }
plugin-editor-full = Text too long: the last change was refused (60 KB at most).
plugin-permission-docker = Use Docker on the chosen hosts (through the SSH connection)
plugin-permission-docker-files = Read and change the compose and .env files of the stacks on these hosts
plugin-permission-tailscale-read = Read the Tailscale status of this computer (machine names, addresses, tags; never a key)
plugin-permission-hosts-propose = Propose hosts to add (Roselet asks you every time; never deletes or changes a host)
plugins-docker-root = Docker access = root access: this plugin will be able to do anything on the ticked hosts (run containers, read their files).
plugins-docker-hosts = Hosts where Docker is allowed:
plugins-docker-no-host = No SSH host saved.
err-plugin-docker-host = Docker is not allowed on this host (tick it in the plugin card)
docker-link-lost = SSH connection lost
docker-link-failed = Docker on { $name }: { $error }
docker-shell-title = Open a shell in “{ $container }” on { $host }?
docker-shell-body = The plugin “{ $plugin }” asks to open a terminal in this container. What you type there runs in the container; the plugin does not see this terminal.
docker-shell-sudo = This host reaches Docker through sudo: sudo will ask for your password in the terminal.
docker-shell-open = Open the shell
docker-shell-busy = A connection to { $name } is already in progress: try again in a moment.
proposed-hosts-title = { $plugin } proposes { $count ->
    [one] one host
   *[other] { $count } hosts
}
proposed-hosts-body = They will be added to the “{ $folder }” folder. Nothing else changes, and each host key is confirmed at the first connection.
proposed-hosts-more = …and { $count } more
proposed-hosts-existing = { $count ->
    [one] One machine is already in your hosts (same address): left as it is.
   *[other] { $count } machines are already in your hosts (same address): left as they are.
}
proposed-hosts-add = { $count ->
    [one] Add the host
   *[other] Add { $count } hosts
}
plugin-gone = Plugin not found
plugin-gone-detail = The plugin list changed. Open Settings › Plugins.
plugin-unofficial = Unofficial plugin
plugin-header-detail = { $section } · by { $author } · Roselet is not responsible for it
plugin-author-unknown = unknown author
plugin-settings-link = Plugin settings
plugin-stopped = Plugin stopped: { $reason }
plugin-restart = Restart the plugin
plugin-loading = Starting the plugin…
plugin-refused = Request “{ $request }” refused: { $reason }
plugins-warning = A plugin is a program written by someone else. It runs isolated: it sees no Roselet secret, has no access to files or the network, and only does what you allow below.
plugins-folder = Plugin folder (one subfolder per plugin: plugin.toml and plugin.wasm)
plugins-rescan = Refresh
plugins-none = No plugin installed.
plugins-status-new = Needs approval
plugins-status-changed = Changed: needs approval again
plugins-status-more = Asks for new permissions
plugins-status-disabled = Disabled
plugins-status-stopped = Stopped
plugins-status-on = Running
plugins-author = Author: { $author }
plugins-no-permission = This plugin asks for no permission.
plugins-ask-warning = UNOFFICIAL plugin: Roselet has not checked this program and is not responsible for it. Only allow it if you trust its author.
plugins-ask-permissions = Requested permissions (you may refuse some):
plugins-approve = Allow and enable
plugins-cancel = Cancel
plugins-changed-detail = The plugin file changed since you allowed it: it will not run until you allow it again.
plugins-more-detail = This version also asks for: { $permissions }.
plugins-review = Review and allow…
plugins-enabled = Enabled
plugins-forget = Remove the approval
plugins-rejected = Folder “{ $folder }” ignored: { $reason }
plugins-approvals-unreadable = Approval file unreadable, no plugin runs: { $error }
plugins-save-failed = Approval not saved: { $error }
err-plugin-folder = the folder “{ $folder }” holds the plugin “{ $id }”: they must have the same name
err-plugin-missing = { $file } is missing
err-plugin-too-large = module too large ({ $size } MB, 32 at most)
err-plugin-changed = the module changed since it was allowed
err-plugin-io = cannot read: { $error }
err-manifest-syntax = unreadable plugin.toml: { $error }
err-manifest-id = invalid id “{ $id }” (3 to 40 characters: a-z, 0-9, -)
err-manifest-version = invalid version “{ $version }” (expected x.y.z)
err-plugin-api = written for plugin API { $found }, this Roselet understands { $supported }
err-plugin-newer-api = this plugin needs a newer Roselet (plugin API { $api })
err-manifest-name = invalid name “{ $name }” (1 to 32 characters)
err-manifest-reserved = “{ $name }” is a name reserved for Roselet
err-manifest-sections = too many sections ({ $count }, 2 at most)
err-manifest-section-id = invalid or duplicate section id “{ $id }”
err-manifest-duplicate = permission “{ $permission }” asked twice
err-plugin-invalid = invalid WebAssembly module: { $error }
err-plugin-imports = the module asks for { $imports }: a plugin may not import anything
err-plugin-export = missing or wrong export: { $export }
err-plugin-start = cannot start: { $error }
err-plugin-too-long = it computed too long without answering
err-plugin-memory = it wanted too much memory (64 MiB at most)
err-plugin-crashed = it crashed ({ $error })
err-plugin-bad-response = invalid response ({ $error })
err-plugin-stopped = it is already stopped
err-plugin-loop = it chained requests endlessly
err-plugin-not-granted = permission not granted ({ $permission })
err-plugin-storage-key = invalid storage key
err-plugin-storage-full = storage full (1 MiB at most)
err-plugin-storage-io = storage not saved: { $error }
err-manifest-public-key = invalid public key (a minisign public key is expected)
err-package-repo = “{ $repo }” is not a GitHub repository (expected: owner/name)
err-package-json = unreadable release description: { $error }
err-package-tag = the release tag “{ $tag }” is not a version (expected: v1.2.3)
err-package-none = the release holds no plugin for version { $version }
err-package-several = the release holds several plugins for version { $version }
err-package-missing = { $file } is missing from the release
err-package-too-large = { $file } is too large ({ $size } bytes)
err-package-not-text = { $file } is not UTF-8 text
err-package-no-key = the manifest has no public_key: a plugin installed from GitHub must be signed
err-package-key-changed = the plugin is now signed by key { $found }, not by key { $pinned } kept at installation. To accept the new key, uninstall the plugin then install it again.
err-package-bad-signature = invalid signature for { $file }
err-package-other-file = the signature of { $file } names another file
err-package-id = the manifest is for plugin “{ $manifest }”, the release for “{ $release }”
err-package-version = the manifest is for version { $manifest }, the release for { $release }
err-package-not-newer = version { $found } is not newer than the installed { $installed }
plugins-install-title = Install from GitHub
plugins-install-placeholder = owner/repository
plugins-install-button = Install
plugins-install-fetching = Looking in github.com/{ $repo }…
plugins-install-failed = Cannot install: { $error }
plugins-install-none = no published release in github.com/{ $repo }
plugins-install-insecure = download address refused (https required): { $url }
plugins-install-from = From github.com/{ $repo } · version { $version } · signatures checked
plugins-install-key = Author’s key: { $key }. It is kept: updates will have to be signed by it.
plugins-update-key = Update from version { $version }, signed by the kept key { $key }
plugins-install-confirm = Install and allow
plugins-update-confirm = Update to { $version }
plugins-install-conflict = a plugin “{ $id }” is already there (copied by hand or installed from another repository): uninstall it first
plugins-install-done = Plugin “{ $name }” { $version } installed
plugins-source-github = Installed from github.com/{ $repo } · key { $key }
plugins-source-manual = Installed by hand (plugin folder)
plugins-check-update = Check for an update
plugins-up-to-date = “{ $name }” is up to date ({ $version })
plugins-rollback = Go back to version { $version }
plugins-uninstall = Uninstall
plugins-uninstall-confirm = Uninstall “{ $name }”? Its files and data will be erased.
plugins-uninstall-yes = Uninstall
plugins-action-failed = Operation failed: { $error }
plugins-rolled-back = Plugin “{ $name }” rolled back to version { $version }
plugins-uninstalled = Plugin “{ $name }” uninstalled

# Plugins page (27b-1b)
page-plugins = Plugins
plugins-subtitle = Install, approve and update plugins. Each one runs isolated and only does what you allow.
status-plugins = Plugins: installation, approvals and updates
plugins-moved = Plugins are managed on their own page, in the left sidebar.
plugins-open-page = Open the Plugins page
plugins-section-display = “{ $section }” section: open as
plugins-display-page = Page
plugins-display-popup = Window
plugin-popup-close = Close
palette-install-plugin = Install a plugin from GitHub

# Official plugins and updates (27b-2)
plugin-official = Official plugin
plugin-header-detail-official = { $section } · by { $author } · official plugin verified by Roselet
status-plugin-official = Plugin “{ $name }” · official · sees no Roselet secret
plugins-install-official-key = Signed by the Roselet “plugins” key.
plugins-official-note = OFFICIAL plugin: its repository is in the signed Roselet list and this package is signed by the “plugins” key. Like any other plugin, it runs isolated and only does what you allow.
plugins-checking = Checking the official list and updates…
plugins-check-failed = Check failed: { $error }
plugins-official-unavailable = The official list is not available yet: all plugins are community plugins.
plugins-official-list = Official list #{ $serial } verified.
plugins-official-none = The official list has not been downloaded yet.
plugins-catalog-title = Official plugins
plugins-catalog-unavailable = The official list is not verified yet: click “Check now”.
plugins-catalog-empty = No official plugin yet.
plugins-catalog-installed = Installed
plugins-catalog-update = Update
plugins-check-now = Check now
plugins-revoked = Version { $version } of this plugin was withdrawn: it no longer runs. Update or uninstall it.
plugins-update-available = Update available: { $version }
plugins-update-now = Update
nav-plugin-updates = { $count } ↑
err-package-reserved = The id “{ $id }” is reserved for the official plugin published by { $official }.
err-package-revoked = Version { $version } of “{ $id }” was withdrawn.
err-official-signature = Official list refused: { $error }
err-official-syntax = Unreadable official list: { $error }
err-official-entry = Official list refused, invalid entry: { $entry }
err-official-older = Official list #{ $found } refused: older than list #{ $known } already kept.

## Step 30 · Local terminal
local-label = Local
local-pill = Local · this machine
local-open = + Local terminal
palette-open-local = Open a local terminal
settings-local-shell = Local shell
settings-local-shell-hint = Program then arguments, for the next local tabs (Ctrl { $shift } N). Empty = the system shell.
err-local-shell = cannot start the local shell “{ $program }”: { $error }
app-session-ended-title = Session ended
local-ended = The local shell stopped.
local-ended-code = The local shell stopped (code { $code }).
local-restart = Restart

## Settings › Import and export

transfer-export-title = Export
transfer-export-hint = One encrypted file with your hosts, folders, snippets, tunnels, trusted server keys and settings, to open on another machine. Your SSH key files and your plugins are not included. Keychain SSH keys go with its secrets.
transfer-password = File password (at least { $min } characters)
transfer-with-secrets = Include the keychain secrets and SSH keys
transfer-secrets-warning = The file will hold all your passwords and the keychain's SSH keys: whoever has the file and its password has everything. Type your master password again to confirm.
transfer-secrets-closed = Keychain secrets are not included. To add them, open the keychain first.
transfer-export = Export…
transfer-exporting = Exporting…
transfer-exported = Export saved: { $file }
transfer-file-kind = Roselet export
transfer-import-title = Import
transfer-import-hint = Nothing is deleted, and nothing is written before you have seen what will change.
transfer-choose = Choose a file…
transfer-file-password = File password
transfer-open = Open
transfer-opening = Opening…
transfer-unreadable = Cannot read { $file }: { $error }
transfer-too-big = This file is larger than { $size } MB: it is not a Roselet export.
transfer-wrong-password = Wrong file password.
transfer-damaged = This file is not a Roselet export, or it is damaged: { $error }
transfer-newer = This file comes from a newer version of Roselet: update the app.
transfer-counts = { $added } to add · { $same } identical · { $different } different
transfer-hosts = Hosts
transfer-folders = Folder settings
transfer-snippets = Snippets
transfer-server-keys = Server keys
transfer-secrets = Secrets
transfer-conflict = When an item exists on both sides with different content
transfer-keep-mine = Keep mine
transfer-take-theirs = Take the file's
transfer-with-settings = Import settings too (language, theme, font, highlighting…)
transfer-open-keychain = The keychain is not open: the secrets in this file will not be imported. Open it, or import the same file again later.
transfer-key-files =
    { $count ->
        [one] { $count } host or folder uses an SSH key file, which is not in the export: copy it yourself.
       *[other] { $count } hosts or folders use an SSH key file, which is not in the export: copy them yourself.
    }
transfer-dropped-jumps = Jump host not imported (missing from the file, or a loop): { $names }
transfer-own-file = Only import a file you exported yourself: it can contain server addresses and commands sent at logon.
transfer-import = Import
transfer-imported =
    { $hosts ->
        [0] Import finished: nothing new to add.
        [one] Import finished: { $hosts } item added.
       *[other] Import finished: { $hosts } items added.
    }
transfer-replaced =
    { $count ->
        [one] { $count } item replaced by the file's.
       *[other] { $count } items replaced by the file's.
    }
transfer-imported-secrets =
    { $count ->
        [one] { $count } secret stored in the keychain.
       *[other] { $count } secrets stored in the keychain.
    }
transfer-backup = Copy of your previous list: { $file }
transfer-backup-failed = Nothing was imported: copying your list failed ({ $error }).

# SSH keys in the keychain (step 39)
err-stored-key = cannot read the SSH key from the keychain: { $error }
vault-lock-for-key = The SSH key of "{ $name }" is in the keychain: enter your master password to connect.
ssh-key-missing = The SSH key chosen for "{ $name }" is not in this keychain: add it from the Keychain page, then choose it in the host or its folder.
form-key-source = Where the key comes from
form-key-file = A key file
form-key-locked = Keychain key (keychain locked)
form-key-gone = Key not in the keychain
form-open-keychain = Open the keychain to see its keys
form-no-stored-key = You can also store a key in the keychain, from the Keychain page: it will follow your exports.
form-stored-key-hint = The key is read from the keychain, which must be open to connect. No passphrase is asked.
ssh-keys-title = SSH keys
ssh-keys-none = No stored key. A keychain key can serve several hosts and follows your exports along with the secrets.
ssh-key-add = Add a key…
ssh-key-name = Key name
ssh-key-passphrase = Key passphrase
ssh-key-add-hint = The original file is neither changed nor deleted. The passphrase is used once and not kept: the keychain protects the key.
ssh-key-save = Store in the keychain
ssh-key-reading = Reading…
ssh-key-name-required = Give the key a name.
ssh-key-name-taken = A key is already called "{ $name }".
ssh-key-passphrase-required = This key is protected: enter its passphrase.
ssh-key-already = This key is already in the keychain, as "{ $name }".
ssh-key-added = Key "{ $name }" stored in the keychain.
ssh-key-copied = Public key of "{ $name }" copied.
ssh-key-copy-public = Copy public key
ssh-key-unused = Not used by any host
ssh-key-used-by = Used by: { $names }
ssh-key-in-use = A host or a folder still uses this key: it was not removed.
ssh-key-remove = Remove
ssh-key-remove-confirm = Remove for good?
transfer-missing-keys =
    { $count ->
        [one] { $count } host or folder uses a keychain key that is not in this file.
       *[other] { $count } hosts or folders use a keychain key that is not in this file.
    }

# Synchronisation (étape 40)
sync-backup-failed = Nothing changed: copying your files failed ({ $error }).
settings-section-sync = Sync
sync-hint = Keep your hosts, snippets, settings and secrets on all your machines, through your own roselet-sync server. The file is encrypted here: the server cannot read it.
sync-needs-keychain = Sync stores its access in the keychain: create it first.
sync-keychain-closed = Open the keychain to sync: your secrets are part of it.
sync-url = Server address (https://…)
sync-token = Token of this machine
sync-token-hint = The token is shown once by the server's “roselet-sync add” command. Each machine needs its own.
sync-connect = Connect
sync-waiting = One moment…
sync-bad-url = This address is not valid. Example: https://jarvis.example.ts.net
sync-not-encrypted = The address must start with https://: over http, your token would cross the network in clear text.
sync-no-token = Paste the token of this machine.
sync-code = Sync code
sync-new-code = This server is empty: this machine is the first one. Here is your sync code, to type on each of your other machines. Only this code is shared: each machine keeps its own master password.
sync-code-warning = Keep this code somewhere safe, not on the server. If you lose both this code and all your machines, nobody can read the file again.
sync-code-kept = I have saved this code
sync-copy = Copy
sync-start = Sync this machine
sync-ask-code = This server already keeps the data of another machine. Type the sync code shown there, in Settings › Sync. It is not a password: this machine can have other hosts and another master password.
sync-check-code = Continue
sync-bad-code = This code is incomplete or has a typing mistake.
sync-preview = Here is what the first sync will do. Nothing is deleted.
sync-counts = { $here } to add here · { $there } to send · { $both } in common
sync-preview-aside =
    { $count ->
        [one] { $count } item differs on both sides: the server's version is taken, yours is set aside and can be taken back.
       *[other] { $count } items differ on both sides: the server's versions are taken, yours are set aside and can be taken back.
    }
sync-preview-renumber = Your oldest hosts get a new identifier: close your sessions and tunnels first. The window may freeze for two seconds.
sync-preview-copies = Your host list and keychain are copied first, next to the originals (.bak).
sync-close-sessions = Close your sessions, transfers and tunnels first, then try again.
sync-linked = This machine is linked to the server.
sync-state-running = Syncing…
sync-state-ok = Up to date. Changes are sent on their own while the keychain is open.
sync-state-never = Not synced yet since Roselet was opened.
sync-state-retry = Waiting, will retry on its own: { $error }
sync-state-stopped = Stopped: { $error }
sync-last = Last sync: { $when }
sync-now = Sync now
sync-stopped = Sync stopped: { $error }
sync-not-saved = The keychain could not be saved: nothing is lost, another attempt will follow.
sync-code-hint = To type on a new machine, whatever its master password. To show the code, enter the one of this machine again.
sync-show-code = Show the code
sync-stop = Stop syncing this machine
sync-stop-warning = Your hosts and secrets stay here and on your other machines. Remember to revoke this machine's token on the server with “roselet-sync revoke”.
sync-stopped-here = This machine is no longer synced.
sync-versions = Previous versions
sync-versions-hint = The server keeps the last 20. Going back to one applies to all your machines; the current version stays in the list.
sync-versions-show = Show versions
sync-version = No. { $number } · { $when } · sent by { $machine }
sync-version-current = Current version
sync-revert = Go back to this one
sync-revert-confirm = Confirm for all my machines
sync-reverted = The older version is now the latest again.
sync-aside =
    { $count ->
        [one] Value set aside (1)
       *[other] Values set aside ({ $count })
    }
sync-aside-hint = Two machines changed the same thing: the first one to reach the server was kept. Here are your values, stored in this keychain only.
sync-aside-notice =
    { $count ->
        [one] Another machine had changed the same thing: your value is set aside in Settings › Sync.
       *[other] Another machine had changed the same things: { $count } of your values are set aside in Settings › Sync.
    }
sync-aside-take = Take back
sync-aside-drop = Discard
sync-aside-taken = Value taken back: it will be sent to your other machines.
sync-aside-gone = “{ $name }” no longer exists: this value cannot be taken back.
sync-aside-unreadable = This value can no longer be taken back: it does not match the current format.
sync-aside-empty = (empty)
sync-kind-host = Host “{ $name }”
sync-kind-folder = Folder “{ $name }”
sync-kind-snippet = Snippet “{ $name }”
sync-kind-host-secret = Login secret of “{ $name }”
sync-kind-action-secret = Action secret or password of “{ $name }”
sync-kind-ssh-key = SSH key “{ $name }”
sync-kind-settings = Settings
err-sync-unreachable = server unreachable ({ $error })
err-sync-refused = the server refuses this machine's token: it is wrong or was revoked.
err-sync-busy = the server is busy.
err-sync-too-big = your data exceeds the allowed size (16 MB).
err-sync-not-roselet = this address answers, but it is not a roselet-sync server.
err-sync-failed = the server has a problem (code { $code }).
err-sync-wrong-code = this sync code is not the one of the data on this server. Use the one shown on a machine that is already linked.
err-sync-damaged = the server's file is damaged or was modified ({ $error }). Nothing changed here.
err-sync-newer = another machine uses a newer version of Roselet: update this one.
err-sync-went-back = the server offers version { $found } but this machine has already seen { $seen }. If you restored or replaced the server, stop syncing here, then link this machine again.
err-sync-wrong-number = the server announces version { $announced }, but the file is version { $inside }. Nothing changed here.
err-sync-version-gone = the server no longer keeps this version.
err-sync-not-unique = a host still has an old identifier (restored file?). Stop syncing here, then link this machine again.
err-sync-crowded = other machines are sending at the same time.

# Bitwarden or Vaultwarden vault (step 44)
settings-section-bitwarden = Vaultwarden / Bitwarden
auth-bitwarden = Bitwarden vault
bw-hint = Connect with the passwords and SSH keys of your vault, without copying them into Roselet. The vault is only read, through "bw", Bitwarden's official tool.
bw-memory = The vault's master password is never kept. Secrets that were read stay in memory until the vault is closed or Roselet locks, and Roselet never writes them to disk.
bw-missing = Bitwarden's "bw" tool was not found on this machine.
bw-restart = After installing it, restart Roselet if it still cannot find it.
bw-check = Check
bw-checking = Reading the account…
bw-logged-out = "bw" is not signed in to any account. In a terminal, once, with the address of your server (the first line is not needed for bitwarden.com):
bw-https = "bw" requires an https address, even on a local network.
bw-account = Account: { $email } on { $server }
bw-closed = The vault is closed. It also opens when you connect to a host that needs it.
bw-opened = { $count ->
    [0] The vault is open. No login or SSH key.
    [one] The vault is open: { $count } login or SSH key.
   *[other] The vault is open: { $count } logins and SSH keys.
 }
bw-listing = Reading the vault's items…
bw-refresh = Refresh
bw-close = Close the vault
bw-open = Open the vault
bw-open-title = Open the Bitwarden vault
bw-open-hint = To read your logins and SSH keys.
bw-open-for-item = This connection uses "{ $name }".
bw-master = Vault master password
bw-opening = Opening the vault, this takes a few seconds…
bw-reading = Reading the secret from the vault…
bw-offline = The vault's server did not answer: Roselet is using the last copy kept by "bw" on this machine.
err-bw-logged-out = "bw" is not signed in to any account: see Settings › Vaultwarden / Bitwarden.
err-bw-wrong-password = Wrong master password.
err-bw-locked = The vault was closed or opened again elsewhere, which ends Roselet's access. Open it again.
err-bw-not-found = This item is no longer in the vault: choose another one in the host or its folder.
err-bw-reprompt = This item asks for the master password every time it is read: Roselet does not use it.
err-bw-empty = This item does not hold the expected password or key.
err-bw-bad-key = The SSH key of this item cannot be read: { $error }
err-bw-timeout = "bw" did not answer in time.
err-bw-invalid = Unreadable answer from "bw". A newer version may be needed.
err-bw-failed = "bw" failed: { $error }
form-error-bitwarden = Choose an item from the vault.
form-bitwarden-hint = The secret is read from the vault when connecting. Roselet only keeps the item's name and identifier. The user is still the one in the General section.
form-bitwarden-chosen = Chosen item: { $name } ({ $kind })
form-bitwarden-search = Search the vault
form-bitwarden-choose = Choose
form-bitwarden-reprompt = asks for the master password every time, cannot be used
form-bitwarden-none = No login or SSH key with that name.
form-bitwarden-more = { $count ->
    [one] { $count } more: refine the search.
   *[other] { $count } more: refine the search.
 }
