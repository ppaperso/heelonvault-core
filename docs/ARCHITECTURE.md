# Architecture du projet

Langue : FR | [EN](ARCHITECTURE.en.md)

Ce document décrit le fonctionnement interne de HeelonVault : organisation du
code, démarrage, modèle de clés, garanties de sécurité à l'exécution. Il
s'adresse aux évaluateurs sécurité, aux administrateurs et aux contributeurs.
Pour installer ou utiliser l'application, voir
[QUICKSTART.fr.md](QUICKSTART.fr.md) et [USER_GUIDE.md](USER_GUIDE.md).

## Vue d'ensemble

HeelonVault est une application desktop **local-first** écrite en Rust :

- interface : GTK4 + libadwaita ;
- stockage : SQLite local, schéma versionné par migrations SQLx appliquées au
  démarrage ;
- chiffrement : AES-256-GCM côté application, dérivation de clé Argon2id ;
- plateformes livrées : Linux x86_64 (AppImage), macOS Apple Silicon (DMG),
  Windows x64 (MSI) ;
- toolchain : Rust (épinglée par `rust-toolchain.toml`, minimum supporté déclaré
  dans les manifestes Cargo), édition 2024.

Aucun serveur n'est requis : les secrets ne quittent pas la machine.

### Diagnostics locaux et frontière réseau optionnelle

La découverte de versions (`heelonvault-app::ui::updates`) est une autre
frontière réseau, indépendante des sessions et des licences : une requête HTTPS
vers `api.github.com/repos/ppaperso/heelonvault-core/releases/latest`, sans
jeton ni donnée de coffre. Consentement, date de tentative et dernier tag stable
connu sont conservés dans `update_preferences.json`, dans le répertoire de
configuration UI de chaque utilisateur du système d'exploitation. L'absence ou
la corruption du consentement interdit le contrôle automatique ; les erreurs de
lecture/écriture sont visibles. Au démarrage, le budget de 24 heures est vérifié
avant le lancement sur Tokio ; le contrôle manuel est indépendant de ce budget.
Les contrôles concurrents sont regroupés et la désactivation annule la requête
en cours. Le client refuse les redirections et borne la connexion à 4 secondes,
l'ensemble de la requête à 8 secondes et le corps à 64 Kio. Seuls des tags
semver stables sont acceptés ; les liens de téléchargement/notes sont construits
sur le dépôt officiel, sans utiliser les URL ni le texte de la réponse. Aucun
téléchargement ou installation automatique.

Le Centre de sécurité utilise le module indépendant de l'UI
`services::security_center` dans un worker. Il ouvre uniquement les coffres
accessibles, charge les éléments chiffrés une fois par coffre et déchiffre
uniquement les mots de passe pour dériver les constats de robustesse et de
réutilisation. Les empreintes restent dans le worker, sont effacées à leur
destruction et n'apparaissent jamais dans les rapports. Les résultats
contiennent des identifiants, métadonnées d'affichage et constats typés ; ils ne
sont pas persistés. L'horloge est fournie au moteur, avec une fenêtre
d'expiration inclusive de 30 jours. L'annulation est vérifiée entre les
opérations. Le verrouillage invalide les résultats et efface le Centre/l'éditeur
; une réponse tardive ne peut pas repeupler la vue.

Core reste sans réseau, propriété vérifiée par les tests de confidentialité. Les
contrôles syntaxiques d'URL sont locaux. La crate workspace non publiée
`heelonvault-url-check` constitue une frontière séparée, appelée par l'éditeur
seulement après consentement pour ce contrôle individuel. Elle reçoit uniquement
l'origine technique, jamais les clés, mots de passe ou chemin/paramètres de
l'URL. Filtrage des IP publiques, validation de toutes les réponses DNS,
connexion à l'IP validée et négociations TLS bornées limitent les accès
involontaires au réseau interne. TLS utilise les racines WebPKI embarquées ; ni
autorité personnalisée, requête HTTP, redirection, contenu web ou service de
réputation. L'abandon du contrôle empêche les travaux de connexion/négociation
suivants ; une résolution DNS système déjà engagée peut finir dans le pool
bloquant Tokio, son résultat étant ignoré.

Les contrôles en ligne révèlent au minimum le domaine et l'IP du client au
résolveur/site. Ils ne modifient ni le fonctionnement hors ligne du coffre ni
son format de sauvegarde. Un certificat TLS valide ne prouve pas la légitimité
ou la fiabilité du site.

## Couches logiques

```text
UI (gtk4/libadwaita)
  -> Services métier
    -> Repositories (SQLx)
      -> SQLite + migrations
```

## Organisation du code

```text
heelonvault-core/
├── crates/
│   ├── heelonvault-core/        # Bibliothèque publique (crates.io) : modèles,
│   │                            # repositories, services, i18n, erreurs —
│   │                            # sans UI ni licence
│   ├── heelonvault-url-check/   # Contrôle DNS/TLS isolé et facultatif
│   ├── heelonvault-app/         # Binaire GTK4
│   │   ├── src/                 # main.rs (composition), ui/ (fenêtres,
│   │   │                        # dialogues, widgets)
│   │   ├── migrations/          # Migrations SQL appliquées au démarrage
│   │   ├── assets/              # CSS, icônes, images embarqués (GResource)
│   │   └── wix/                 # Définition de l'installeur Windows (MSI)
│   └── sqlx-shim/               # Shim local SQLx
├── linux/  macos/               # Lanceurs AppImage et bundle macOS
├── scripts/                     # Lancement dev, installation Linux système, SBOM
├── docs/                        # Documentation publiée (docs/internal/ : mainteneurs)
├── Cargo.toml                   # Workspace
├── clippy.toml                  # Politique Clippy sécurité
└── rust-toolchain.toml          # Toolchain épinglée
```

- `heelonvault-core` contient tout ce qui ne dépend ni de l'interface ni de la
  licence. Il n'initialise jamais de subscriber `tracing`.
- `heelonvault-app` assemble les services locaux et l'interface GTK.

## Flux de démarrage

1. `main.rs` fixe les variables de rendu GTK (dont `GSK_RENDERER`) **avant** de
   lancer Tokio.
2. Initialisation du runtime Tokio et des logs.
3. Ouverture de la base SQLite (chemin résolu comme décrit dans [Chemins de
   données](#chemins-de-données)).
4. Application des migrations SQL. Le dossier est cherché dans cet ordre :
   `HEELONVAULT_MIGRATIONS_DIR`, puis à côté de l'exécutable, puis dans le
   dossier courant. Les paquets AppImage, DMG et MSI renseignent ce chemin vers
   leurs migrations embarquées.
5. Construction des repositories et services.
6. Premier lancement : assistant d'initialisation. Sinon : écran de connexion,
   puis fenêtre principale.

### Fin de l'assistant d'initialisation

Une initialisation réussie n'ouvre **pas** de session. `bootstrap_flow.rs`
efface la clé de compte (drop du `BootstrapResult`), positionne le drapeau
partagé avec le handler `close_request` (sinon la fermeture serait traitée comme
une annulation et quitterait l'application), ferme l'assistant puis appelle
`on_bootstrap_completed(username)`. `main.rs` repasse en mode connexion et
présente un `LoginDialog` normal, sur lequel `show_account_created()`
pré-remplit l'identifiant.

## Modèle de clés

- **Clé de compte** (`services/account_key.rs`) : clé aléatoire de 32 octets qui
  enveloppe toutes les clés de coffre d'un compte. Elle n'est stockée que
  chiffrée :
  - sous le mot de passe maître (enveloppe de mot de passe, `auth_service`) ;
  - sous la phrase de récupération de 24 mots (dérivation séparée par domaine).
- **Clés de coffre** : une par coffre, enveloppée par la clé de compte du
  propriétaire et, pour un coffre partagé, par celle de chaque membre.
- **Secrets** : chiffrés en AES-256-GCM sous la clé de leur coffre.

### Liaison des valeurs chiffrées

Chaque valeur chiffrée de la base est authentifiée avec l'emplacement pour
lequel elle a été écrite (`services::aad`). Il n'existe aucun moyen de chiffrer
sans contexte (`AadContext`). Les données associées sont, dans cet ordre :

```text
len || "heelonvault-sqlite"
version (1 octet)
len || table
len || colonne           (champ scellé : metadata_json/<clé JSON>)
len || id enregistrement (16 octets)
len || portée            (type : 0 aucune, 1 compte, 2 coffre ; puis id, 16 octets)
```

Chaque `len` est un entier de 32 bits gros-boutiste : deux contextes différents
ne donnent jamais les mêmes octets. La valeur enregistrée est
`"HVRB" || version || nonce (12) || chiffré et tag`.

<!-- markdownlint-disable MD013 -->

| Valeur | Enregistrement | Portée |
| ------ | -------------- | ------ |
| `users` : `password_envelope`, `recovery_key_envelope`, `recovery_phrase_envelope`, `totp_secret` | compte | aucune |
| `vaults.vault_key_envelope` | coffre | propriétaire |
| `vault_key_shares.key_envelope` | coffre | destinataire |
| `secret_items` : `secret_blob`, `file_blob_ref`, `ssh_passphrase_sealed`, `totp_sealed` | secret | coffre |
| `password_history.encrypted_secret_blob` | secret | coffre |

<!-- markdownlint-enable MD013 -->

Les enveloppes de mot de passe et de clé de récupération gardent leur propre
structure, avec un octet de version, et utilisent les mêmes données associées.
Une enveloppe de clé de récupération au format v1 reste lisible avec la phrase,
mais n'est convertie au format lié que lorsque la phrase est ressaisie :
réinitialisation par le parcours de récupération, ou export de sauvegarde après
vérification de la phrase.

- **Anciennes valeurs** : elles ne portent aucun contexte. La première connexion
  les lie (`services::record_binding`), une transaction par coffre, corbeille et
  historique compris, puis écrit une enveloppe de mot de passe de version 3.
  Cette version signifie que toutes les valeurs sont liées : une valeur sans
  marqueur est alors refusée, jamais relue à l'ancienne. Si un coffre ne s'ouvre
  pas, le compte garde son enveloppe de version 2 et la migration est retentée à
  la connexion suivante.
- **Compte legacy d'une base multi-comptes** : un compte encore au format
  legacy (clé maître dérivée du mot de passe) dans une base qui contient
  plusieurs comptes garde son enveloppe, à la connexion comme au changement de
  mot de passe. Une enveloppe legacy ne peut pas enregistrer que la liaison est
  faite : ses valeurs sont liées puis revérifiées à chaque connexion. Le
  passage à une clé de compte à la première connexion n'a lieu que si le compte
  est le seul de la base.
- **Fichiers de sauvegarde** : ils utilisent d'autres données associées, sous
  d'autres clés : l'en-tête du fichier pour le contenu des `.hvb` et `.hvba`, un
  libellé et le compte pour la clé de données des `.hvba`. Aucune ne peut égaler
  celle d'une valeur de la base, qui commence toujours par un octet nul.
- **Historique des mots de passe** : la donnée associée de
  `password_history.encrypted_secret_blob` lie la valeur au secret, pas à la
  ligne d'historique : les entrées d'un même secret sont interchangeables et
  leur ordre n'est pas authentifié.
- **Limites** : un échange fait avant la migration n'est pas détectable, ni le
  remplacement de toute la base par une copie plus ancienne. Réinjecter une
  ancienne enveloppe de mot de passe de version 2 rouvre la migration à la
  connexion suivante et rend à nouveau lisibles les valeurs non liées remises
  en place : quiconque peut écrire dans le fichier de base local peut restaurer
  un état antérieur, comme en remplaçant toute la base.

Conséquences :

- **Changement de mot de passe maître** (`UserService::change_master_password`)
  : la clé de compte ne change pas, seule l'enveloppe de mot de passe est
  réécrite. Les coffres et les secrets ne sont pas rechiffrés. Un ancien compte
  (format antérieur à la clé de compte) est migré lors de ce changement : clés
  de coffre, secret TOTP et matériel de récupération sont réenveloppés dans une
  seule transaction (`rekey_service.rs`).
- **Récupération** : la phrase de récupération rouvre la clé de compte et permet
  de définir un nouveau mot de passe sans perdre les coffres
  (`recovery_service.rs`, `login_dialog/restore_flow.rs`). Un vérificateur
  stocké permet de contrôler la phrase sans la conserver.

## Vue UI principale

La fenêtre principale utilise un `GtkStack` racine pour éviter les dialogues
modaux sur les flux les plus fréquents :

- `entries_view` : liste principale des secrets ;
- `secret_editor_view` : création / modification inline ;
- `profile_view` : page `Profil & Sécurité`.

La barre latérale reste visible pendant les opérations de profil et d'édition.
Le badge profil ouvre un popover en lecture seule avec l'historique récent des
connexions.

### Affichage des secrets : cartes ou liste

`entries_view` repose sur un unique `GtkFlowBox` (`secret_flow`), quel que soit
le mode d'affichage (`SecretViewMode::Grid` / `List`, défini dans
`ui/view_preferences.rs`) :

- `center::apply_view_mode_to_flow` règle le conteneur (grille multi-colonnes,
  ou une colonne pleine largeur + classe CSS `main-secret-list`) ;
- `SecretCard::new(data, mode)` construit une carte ou une ligne compacte à
  partir des mêmes briques (titre, badges, actions), en conservant les mêmes
  boutons d'action ;
- le mode courant vit dans `FilterRuntime::view_mode` ; la bascule
  (`events::setup_view_mode_handlers`) persiste le choix puis reconstruit les
  widgets depuis le dernier chargement (`SecretListCallbacks::rerender`), sans
  requête ni déchiffrement. Un rechargement complet n'a lieu que si rien n'a
  encore été chargé.

Filtre, tri, recherche, compteurs et raccourcis clavier ne dépendent donc pas du
mode. Le choix est persisté par installation dans `ui_view_preferences.json`
(même répertoire que `ui_main_window_state.json`).

### Liste des secrets : aucune valeur en clair dans l'interface

`window/refresh.rs` construit un unique `SecretFlowContext` partagé par deux
callbacks (`SecretListCallbacks`) : `reload` (base de données) et `rerender`
(widgets seuls). `secret_flow.rs` est découpé en trois temps :

1. **Chargement** (`refresh_secret_flow`, thread dédié) : pour chaque secret,
   `get_secret()` déchiffre la valeur, dont on ne dérive que `has_secret`,
   `is_weak` et une empreinte SHA-256 ; le clair reste dans le `SecretBox` du
   service (effacé au drop). `finalize_rows` marque les doublons puis abandonne
   les empreintes **dans le thread de chargement**. La copie de la clé maître
   transmise est un `Zeroizing<Vec<u8>>`.
2. **Rendu** (`render_secret_rows`) : construit cartes ou lignes à partir de
   `LoadedSecrets` (métadonnées + compteurs d'utilisation vivants,
   `Rc<Cell<u32>>`), conservé dans le contexte pour `rerender`.
3. **Copie à la demande** (`PasswordCopier::copy`) : instantané de la clé de
   session (refus si verrouillée), `open_vault_for_user` (revérifie les droits —
   un partage révoqué n'est plus copiable), `get_secret`, copie via
   `sensitive_clipboard`, puis effacement. Le bouton est désactivé et un drapeau
   `in_flight` bloque les ré-entrées (`Ctrl+C` émet `clicked` même sur un bouton
   insensible).

Invariant : `SecretRowView` / `SecretRowData` ne contiennent **jamais** de
valeur secrète. Le login et l'URL ne sont pas chiffrés (`metadata_json`) et
restent donc copiables directement. Le surcoût par copie (quelques requêtes
SQLite + un déchiffrement AES) est imperceptible.

Deux valeurs secrètes seulement sont rangées dans `metadata_json`, toujours
**scellées** (AES-256-GCM sous la clé du coffre, module
`services::sealed_field`) :

- la phrase secrète d'une clé SSH (clé `ssh_passphrase_sealed`, module
  `services::ssh_passphrase`). `SecretService` refuse toute écriture de
  l'ancienne clé en clair `ssh_passphrase`, et les valeurs en clair héritées
  sont scellées juste après le déverrouillage ;
- la configuration TOTP d'un site attachée à un mot de passe (clé
  `totp_sealed`, URI `otpauth://` normalisée, module `services::totp_entry`).
  La liste ne lit que la période et le nombre de chiffres, rangés en clair
  (`totp_period`, `totp_digits`), pour animer le compte à rebours ; le code
  est calculé à la demande dans un thread de travail, après réouverture du
  coffre, puis affiché jusqu'à son expiration ou copié via `copy_sensitive`.

Un déplacement entre coffres rescelle ces valeurs dans la même écriture que la
valeur chiffrée, refusée si les métadonnées ont changé depuis leur lecture.

Limite connue : `get_secret()` relit chaque secret en base alors que
`list_by_vault()` vient de le charger (N+1 requêtes). La corriger demande une
nouvelle méthode sur le trait public `SecretService` de `heelonvault-core` :
reportée à un lot dédié.

### Indicateur d'exposition du presse-papiers

`ui/sensitive_clipboard.rs` publie un `Exposure` (`Idle`, `Decrypting`,
`InClipboard { kind, copied_at, expires_at }`) à chaque changement : copie
(`copy_sensitive(text, SensitiveKind, délai)`), expiration, `clear_now()`,
remplacement du presse-papiers par une autre application (signal `changed` avec
`is_local() == false` : la valeur est effacée tout de suite, sans toucher au
nouveau contenu), et déchiffrement en cours (`begin_decrypting()` renvoie un
garde RAII tenu par `PasswordCopier`).

- `subscribe()` appelle l'abonné immédiatement puis à chaque changement, jusqu'à
  ce qu'il renvoie `ControlFlow::Break`. Les notifications sont émises **après**
  libération de l'état interne (un abonné peut rappeler `clear_now()`), et les
  abonnements créés pendant une notification sont conservés.
- `ui/widgets/clipboard_indicator.rs` : bouton de la barre d'en-tête (icône +
  anneau dessiné en cairo dans un `DrawingArea`). Il ne détient que des
  références faibles, si bien que l'abonnement s'éteint avec la fenêtre
  principale recréée à chaque connexion. L'anneau n'est animé (tick callback)
  que pendant une exposition ; au repos il ne coûte rien. Un clic appelle
  `clear_now()`.
- Les libellés ne revendiquent que ce que l'application maîtrise : jamais «
  aucun secret en mémoire ».

## Session et sécurité à l'exécution

### Déverrouillage rapide par code PIN

- `pin_cache_service` : cache en mémoire de la clé maître, protégé par Argon2id
  (8 Mio, t=3) + AES-256-GCM, **jamais persisté sur disque**.
- `pin_setup_dialog` : activation / désactivation depuis le profil (4 à 8
  chiffres).
- `pin_unlock_dialog` : saisie du PIN au déverrouillage après auto-verrouillage.
- Garde-fous : 3 tentatives par cache, expiration dure à 12 h, liaison au
  `user_id`, nonce AES-GCM aléatoire par activation, effacement `zeroize` au
  `Drop`.
- Badge PIN dans la barre de titre avec minuteur de session (nominal,
  avertissement, critique).

### Anti force brute

- Par identifiant : délai progressif entre les échecs de connexion.
- TOTP : un code valide ne peut pas être rejoué immédiatement.

### Fin de session

- Fermer la fenêtre principale et l'auto-verrouillage provoquent une déconnexion
  propre et le retour à l'écran de connexion (ou au déverrouillage par PIN s'il
  est actif).
- L'historique des connexions est stocké dans `login_history`.

### Durcissement mémoire

- Les clés transitent dans des types qui s'effacent à la libération
  (`SecretBox`, `Zeroizing`). `try_pin_unlock` renvoie un `Zeroizing<Vec<u8>>` ;
  le callback de déverrouillage reçoit `Option<Zeroizing<Vec<u8>>>`.
- `clippy.toml` interdit `unwrap()` / `expect()` sur `Result` et `Option` : une
  panique ne doit pas pouvoir exposer de donnée sensible dans un message
  d'erreur.
- `.cargo/config.toml` impose `-D warnings` et `-D unsafe_code` à tout le
  workspace.

## Import CSV

- UI en 3 phases : prévisualisation, progression (`import_progress_dialog`),
  résumé final.
- Traitement ligne par ligne, tolérant aux erreurs, avec bilan agrégé (importés,
  en échec, détail par ligne).
- Les lignes rejetées sont écrites dans `csv_import_rejects_*.txt`, dans le
  dossier des logs.

## Recherche

Champs indexés : titre, login, email, URL, notes, catégorie, tags, type de
secret.

- normalisation casse / accents (Unicode) ;
- syntaxe par champ (`email:`, `tag:`, `type:`…), `champ: valeur` équivaut à
  `champ:valeur` ;
- tolérance légère aux fautes pour les termes suffisamment longs ;
- barre de recherche en tête du panneau des secrets, avec un choix de portée
  **Ce coffre | Tous les coffres** : recherche dans le coffre actif ou dans tous
  les coffres accessibles.

## Chemins de données

Le chemin de la base peut toujours être imposé par `HEELONVAULT_DB_PATH`, celui
des logs par `HEELONVAULT_LOG_DIR`. Sans ces variables :

<!-- markdownlint-disable MD013 -->

| Installation | Base de données | Logs |
| ------------ | --------------- | ---- |
| Windows (MSI) | `%LOCALAPPDATA%\Heelonys\HeelonVault\data\heelonvault\data\heelonvault-rust.db` | `…\heelonvault\logs\` |
| macOS (DMG) | `~/Library/Application Support/fr.Heelonys.HeelonVault/heelonvault/data/heelonvault-rust.db` | `…/heelonvault/logs/` |
| Linux (AppImage, installation système « Personnel ») | `~/.local/share/heelonvault/heelonvault-rust.db` | `~/.local/state/heelonvault/logs/` |
| Linux (installation système « Entreprise ») | `/var/lib/heelonvault/heelonvault-rust.db` | `/var/log/heelonvault/` |
| Développement (`scripts/run-dev.sh`) | `data/heelonvault-rust-dev.db` | `./logs/` |

<!-- markdownlint-enable MD013 -->

Sous Linux, ce sont les lanceurs (AppRun de l'AppImage, `run.sh` de
l'installation système) qui renseignent ces variables ; sous Windows et macOS,
l'application applique elle-même ces défauts.

## Logs

- Rotation quotidienne via `tracing-appender` ; fichiers JSON
  `heelonvault_YYYYMMDD.log`.
- Niveau : `RUST_LOG` (prioritaire), sinon `HEELONVAULT_LOG_LEVEL`. Défaut :
  `info` pour un build release, `debug` pour un build de développement. Les
  modules sensibles (crypto, secrets, authentification, coffres) restent
  plafonnés à `warn` sauf s'ils sont nommés explicitement dans le filtre.
- Les journaux ne contiennent aucune valeur secrète (vérifié par la suite de
  tests `privacy_no_secret_in_logs`).

## Chaîne d'approvisionnement

- Politique **zéro avertissement** : `cargo audit` et `cargo deny check` doivent
  être propres avant toute fusion, sans exception permanente.
- SBOM CycloneDX du binaire livré, publié et attesté à chaque release : voir
  [SECURITY.fr.md](../SECURITY.fr.md#14-securite-de-la-chaine-dapprovisionnement-et-sbom).
- La crate `heelonvault-core` suit semver : `cargo semver-checks` en CI refuse
  une rupture d'API sans version majeure.

## Tests

Les tests d'intégration vivent dans `crates/heelonvault-core/tests/` et
utilisent une vraie base SQLite. Ils couvrent notamment la cryptographie,
l'authentification et la force brute, le contrôle d'accès, l'injection SQL,
l'absence de secret dans les logs, le RGPD (effacement, portabilité), la
sauvegarde et la migration des clés de compte (`account_rekey_integration`).
Pour les lancer, voir [DEVELOPMENT.fr.md](internal/DEVELOPMENT.fr.md).
