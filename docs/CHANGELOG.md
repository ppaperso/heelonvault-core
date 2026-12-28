# Journal des modifications — HeelonVault

Langue: FR | [EN](CHANGELOG.en.md)

Toutes les modifications notables sont documentées ici, par version
décroissante. Format inspiré de [Keep a Changelog](https://keepachangelog.com/).

---

## Non publié

## [4.0.0] — 2026-12-28

> Le dépôt privé `heelonvault-premium` est retiré : ce dépôt ne contient plus
> que le code communautaire. Les fonctionnalités Premium (gestion des
> utilisateurs, équipes et coffres partagés, rapports d'audit certifiés,
> console de confiance, connexion Pro Santé Connect, badge d'édition) ne sont
> plus compilées ni affichées.

### Changements incompatibles (API de `heelonvault-core`)

- Version majeure 4.0.0 pour tout le produit : les types et traits liés aux
  licences sont retirés de l'API publique — `models::License`,
  `models::LicenseTier`, `models::SignedLicense`,
  `services::license_provider::{LicenseProvider, CommunityLicenseProvider}`,
  `services::audit_report_provider` (dont `AuditReportProvider`,
  `CommunityAuditReportProvider`, `ReportError`, `GeneratedAuditReport`),
  la variante `AppError::LicenseExpired` et les actions d'audit
  `LicenseCheck*`.
- Les implémentations communautaires qui renvoyaient seulement
  `AppError::FeatureNotAvailable` sont retirées : `services::team_service`
  (`TeamService`, `CommunityTeamService`, `KeyShare`, `KeyRotationResult`),
  `services::federated_auth_service` (`FederatedAuthService`,
  `CommunityFederatedAuthService`, `AuthorizationStart`,
  `FederatedAuthSession`) et, dans `services::admin_service`, le trait
  `AdminService`, `CommunityAdminService` et `CreateUserResult`. La variante
  `AppError::FeatureNotAvailable` est supprimée. L'amorçage du premier
  administrateur (`bootstrap_first_admin_with_recovery`, `BootstrapResult`)
  est inchangé.
- La couche équipes est retirée : `models::{Team, TeamMember, TeamMemberRole}`,
  `repositories::team_repository`, le paramètre de type du dépôt d'équipes de
  `VaultServiceImpl` (son `new` prend un argument de moins),
  `VaultAccessKind::TeamShare`, `Resource::Team`,
  `Action::{TeamManageMembers, TeamReadMembers}`, le champ `has_team_share` de
  `Resource::Vault`, `AccessDeniedReason::{TeamLeaderRequired,
  TeamMembershipRequired}`, les actions d'audit `Team*` et
  `VaultSharedWithTeam`, `VaultRepository::{replace_all_key_shares,
  delete_key_shares_for_user_via_team}`, `VaultKeyShareEnvelope` et le
  paramètre `granted_via_team` de `VaultRepository::insert_key_share`.
- **Rupture d'API** : les modules publics
  `repositories::ip_rate_limit_repository` et
  `services::ip_rate_limit_service`, ainsi que `services::ServiceError` (qui ne
  contenait que `Placeholder`), sont supprimés. Le verrouillage par compte est
  conservé. La migration 0016 et la table `login_attempts_ip` restent inchangées,
  mais ne sont plus utilisées par l'application.
- Compléments liés à ces retraits : les méthodes
  `AuditService::{log_license_check_success, log_license_check_failure}` et la
  structure `FederatedUserProfile` sont supprimées ; les modules
  `repositories::ip_rate_limit_repository` et
  `services::ip_rate_limit_service` emportent leurs traits
  (`IpRateLimitRepository`, `LocalIpRateLimitRepository`,
  `CombinedRateLimitService`, `LocalCombinedRateLimitService`), leurs
  implémentations (`SimpleIpRateLimitServiceImpl`,
  `CombinedRateLimitServiceImpl`) et leurs types (`IpRateLimitPolicy`,
  `CombinedRateLimitPolicy`, `IpRateLimitStatus`, `IpLoginAttempt`,
  `SqlxIpRateLimitRepository`). La suppression de variantes renumérote
  les discriminants (sans contrat de valeur, énumérations sans `repr`) de
  `AccessDeniedReason::VaultAccessDenied` et `Action::BackupRestore`.
- Le chiffrement désigne toujours l'enregistrement visé :
  `CryptoService::{encrypt, decrypt}` deviennent `encrypt_with_aad` et
  `decrypt_with_aad`, qui prennent un `services::aad::AadContext` ;
  `decrypt_unbound` ne sert qu'à lire les anciennes valeurs. Les fonctions de
  `account_key`, `auth_service`, `ssh_passphrase` et `totp_entry` prennent le
  compte ou le secret (`SecretRef`) auquel appartient la valeur,
  `SecretService` gagne `create_secret_with_id` et
  `MasterKeyRotationRepository` les lectures et écritures de la migration.

### Modifications

- L'application GTK ne propose plus les pages utilisateurs/équipes, la section
  d'administration, le menu de certification, le badge de licence dans
  l'en-tête et à la connexion, ni le bouton Pro Santé Connect.
- La fonctionnalité `premium`/`licensing` et la dépendance
  `heelonvault-premium` sont supprimées du workspace.
- Vos coffres, entrées et sauvegardes `.hvb` / `.hvba` sont conservés. La
  première connexion rechiffre les valeurs enregistrées (voir « Sécurité et
  dépendances » plus bas) ; **une version antérieure ne peut plus ouvrir la
  base ensuite**. Un coffre qu'un autre compte
  vous avait partagé via une équipe n'apparaît plus et ne peut plus être
  ouvert ; les coffres dont vous êtes propriétaire ne sont pas concernés. Les
  données d'équipe ne sont pas supprimées de la base.
- L'application n'enregistre plus les événements d'audit dans la table
  `audit_log`. Les entrées existantes restent dans la base ; les journaux
  JSON de diagnostic sont distincts.
- L'éditeur de clé SSH est plus compact et plus lisible : la passphrase tient
  sur une ligne juste sous la clé privée, n'apparaît que lorsqu'elle peut
  servir (masquée pour une clé non chiffrée) et devient obligatoire (`*`)
  pour une clé chiffrée. Le badge chiffrée / non chiffrée suit la clé collée
  comme importée, et une passphrase refusée à la sauvegarde est signalée sous
  son champ, qui reçoit le focus. Les autres erreurs du formulaire
  s'affichent au-dessus du bouton d'enregistrement. Le bouton d'import est
  plus discret et la clé s'affiche en police à chasse fixe.
- L'éditeur de clé SSH peut importer un fichier de clé existant
  (**Importer depuis un fichier…**) : une clé privée remplit le champ de clé
  privée, une clé publique (`.pub`) remplit le champ de clé publique, et une
  clé privée chiffrée invite à saisir la passphrase. L'import d'une clé privée
  récupère aussi le fichier `.pub` situé à côté (même nom avec `.pub` ajouté)
  pour remplir le champ de clé publique ; un message d'avertissement invite à
  importer ou coller la clé publique quand aucun fichier voisin exploitable
  n'existe. Les fichiers sont détectés à partir de leur contenu (1 Mo maximum,
  UTF-8) ; les fichiers non reconnus sont refusés avec un message traduit. Le
  fichier source n'est jamais modifié et son contenu n'atteint jamais les
  journaux.
- L'éditeur de clé SSH peut générer une paire de clés ed25519 (**Générer…**)
  au lieu d'importer un fichier : un dialog demande une passphrase optionnelle
  (la clé privée exportée est alors chiffrée avec) et un commentaire optionnel
  pour la ligne de clé publique, puis remplit les champs comme un import. La
  génération s'exécute hors du thread de l'interface et la clé produite est
  revérifiée avec sa passphrase avant d'être présentée.
- `heelonvault-core` ajoute `services::ssh_key_file` (détection du contenu et
  lecture plafonnée des fichiers de clé SSH).
- `heelonvault-core` ajoute `services::ssh_key_generate` (génération de paires
  ed25519, export OpenSSH chiffré avec passphrase optionnelle, revérifié avant
  retour).
- La fiche d'une clé SSH offre **Exporter…** en modification : un dialog
  pré-remplit le dossier (`~/.ssh` par défaut) et le nom de fichier (dérivé du
  titre, modifiable), puis écrit la paire sans jamais écraser un fichier
  existant — clé privée en `0o600`, ligne publique `.pub` en `0o644`, liens
  symboliques refusés et message traduit en cas de collision. La clé privée
  n'est déchiffrée qu'au moment de l'export, hors du thread de l'interface.
- `heelonvault-core` ajoute `services::ssh_key_export` (destination `~/.ssh`
  créée en `0o700`, écriture exclusive avec permissions dès la création,
  refus des collisions et des liens symboliques, nom de fichier assaini).
- La sauvegarde d'une clé SSH vérifie désormais la passphrase saisie contre la
  clé : une passphrase erronée sur une clé OpenSSH chiffrée bloque la
  sauvegarde avec un message traduit, et une passphrase saisie pour une clé
  non chiffrée est refusée. Une clé chiffrée ne peut pas être sauvegardée sans
  sa passphrase (création, changement de clé ou retrait explicite en
  modification), et l'éditeur affiche un badge chiffrée / non chiffrée après
  un import. En modification, la passphrase saisie est vérifiée contre la clé
  stockée. Les passphrases des clés PEM/PKCS#8 ne peuvent pas être vérifiées
  (sauvegarde autorisée). `heelonvault-core` ajoute
  `services::ssh_key_verify` et la variante `AppError::SshKeyRejected`.
- En modification, le type d'un secret n'est plus changeable : seul le bouton
  du type actuel reste visible et la rangée est désactivée (le type est
  immuable en base). En création, les quatre types restent proposés.
- La création et la modification d'un secret autre qu'un mot de passe (jeton
  API, clé SSH, document sécurisé) n'affichent plus les champs « Nom
  d'utilisateur » et « URL », qui n'ont de sens que pour les mots de passe. Le
  badge « Incomplet » d'une carte ne signale plus l'absence de login ou d'URL
  pour ces types : il ne concerne que les mots de passe, ou toute entrée sans
  valeur enregistrée.
- La modification d'un mot de passe distingue l'aperçu généré de la valeur
  prête à enregistrer. Les anciens mots de passe sont chiffrés et les dix
  derniers ne peuvent pas être réutilisés pour la même entrée. Une migration
  est appliquée au premier lancement ; l'historique commence au premier
  remplacement après la mise à jour.
- Les implémentations personnalisées de `SecretRepository` doivent prendre en
  charge les nouvelles méthodes d'historique, de rotation et de déplacement
  pour modifier ou déplacer un mot de passe.
- Les documents sécurisés se choisissent avec **Parcourir…** et leur contenu
  est chiffré dans le coffre (10 Mo maximum), au lieu d'enregistrer seulement
  leur chemin. Les exécutables, scripts, fichiers Office à macros, raccourcis
  et images disque sont refusés, y compris renommés. **Exporter…** restaure
  une copie du document ; l'export est journalisé. Les anciennes entrées
  gardent leur chemin jusqu'à ce que le fichier soit choisi à nouveau.
- `heelonvault-core` ajoute `services::document_policy` et la variante
  `AppError::DocumentRejected` ; `SecretService` refuse un document exécutable
  ou au type interdit.
- L'option « Afficher le secret actuel dans l'éditeur » (Profil & Sécurité)
  pré-remplit désormais aussi les tokens API et les clés privées SSH à
  l'ouverture de l'éditeur, et plus seulement les mots de passe. Enregistrer
  sans modifier la valeur conserve le chiffré stocké. Les documents sécurisés
  restent derrière le flux « Exporter… ».
- Un mot de passe peut enregistrer le code TOTP (double authentification) du
  site (#159) : collez dans l'éditeur le lien `otpauth://totp/…` ou la clé
  secrète affichée par le site. L'éditeur montre le code en direct. Sur la
  carte (grille et liste), un cercle animé décompte la validité du code avec
  les secondes restantes ; le code est masqué, un clic l'affiche jusqu'à son
  expiration, un second clic le copie. À 9 secondes ou moins, cercle et code
  passent en rouge et le code pulse. Le bouton horloge copie le code du
  moment, calculé à la demande comme la copie d'un mot de passe (presse-papiers
  effacé après son délai habituel, indépendant de la validité du code). La clé
  est chiffrée avec la clé du coffre et suit l'entrée lors d'un déplacement.
  La recherche `type:totp` liste ces entrées.
- Connexion d'un compte administrateur : le badge « Admin » n'est plus ajouté
  deux fois à l'en-tête (avertissement `Gtk-CRITICAL gtk_box_append` au
  démarrage de la fenêtre principale). Il s'affiche désormais après le badge
  PIN et son infobulle suit le changement de langue sans redémarrage.

### Sécurité et dépendances

- Chaque valeur chiffrée de la base est désormais liée à son emplacement
  (table, colonne, enregistrement, et coffre ou compte propriétaire) par les
  données associées d'AES-256-GCM. Une valeur copiée vers une autre ligne, une
  autre colonne ou un autre champ scellé des métadonnées ne se déchiffre plus,
  pas plus qu'une valeur tirée d'un fichier de sauvegarde. Les valeurs
  existantes sont converties à la première connexion, sans changer de clé ni de
  mot de passe ; une ancienne valeur remise ensuite dans la base est refusée.
  Les formats des fichiers `.hvb` et `.hvba` ne changent pas.
- Dans une base multi-comptes, un compte encore au format le plus ancien garde
  son enveloppe de clé maître : ses valeurs sont liées et revérifiées à chaque
  connexion. Une enveloppe de récupération au format v1 n'est convertie que
  lorsque la phrase est ressaisie. Réinjecter une ancienne enveloppe de mot de
  passe de version 2 rouvre la migration et rend à nouveau lisibles les
  valeurs non liées : limite connue du modèle de menace local, détaillée dans
  l'architecture.
- La migration d'un compte au format le plus ancien ne perd plus les clés des
  coffres placés dans la corbeille : leurs secrets restent restaurables.
- `serde_json` 1.0.154 → 1.0.157 corrige RUSTSEC-2026-0649 (un `RawValue`
  désérialisé depuis une map échappait à la validation JSON), RUSTSEC-2026-0650
  (débordement de pile à l'analyse d'une entrée non fiable) et
  RUSTSEC-2026-0659 (message d'erreur non UTF-8 pour une clé de map `bool`).
  `serde`, `serde_core` et `serde_derive` 1.0.229, retirées de crates.io,
  passent en 1.0.230. Aucune autre dépendance ne change ; SBOM régénéré
  (#138).
- La feature `tls-rustls-ring-webpki` de `sqlx` est retirée des dépendances de
  `heelonvault-core` : le coffre est 100 % SQLite local et cette feature
  n'ajoutait que rustls, ring et webpki-roots au graphe de dépendances. Les
  crates en aval qui comptaient sur cette unification transitive de features
  doivent désormais la déclarer eux-mêmes.
- Les métadonnées de workspace (`edition`, `rust-version`, `authors`,
  `license`, `repository`) et les versions des dépendances partagées sont
  factorisées dans le `Cargo.toml` racine (`[workspace.package]` et
  `[workspace.dependencies]`) ; les crates membres héritent via
  `workspace = true`. Aucun changement de code ni de numéro de version.
- La toolchain épinglée de développement et de livraison passe de Rust 1.100.0
  à 1.101.0, tandis que la MSRV reste 1.98. Seize dépendances verrouillées
  sont mises à jour, dont `flate2` 1.2.0, `tokio` 1.55.1 et `uuid` 1.30.0 ;
  `sirocco` 0.4.3 et `adler32furious` 0.1.2 entrent dans le lockfile et le SBOM
  comme moteur optionnel de `flate2`, que HeelonVault n'active pas : elles ne
  sont pas compilées dans l'application. `target-lexicon` reste à 0.13.5,
  version exacte requise par `cfg-expr`. Le SBOM est régénéré.
- La construction locale du MSI Windows utilise désormais `--locked` : elle
  échoue au lieu de résoudre silencieusement des dépendances différentes du
  `Cargo.lock` audité.
- Le TOTP de connexion n'essaie plus une clé de développement historique
  codée en dur. Les secrets scellés avec cette clé publique sont refusés au
  lieu d'être migrés automatiquement ; les très anciennes bases concernées
  peuvent d'abord se connecter avec la 3.0.0 pour tenter leur migration, sinon
  passer par la récupération puis réactiver le TOTP. Un échec de déchiffrement
  est journalisé, et la structure d'installation TOTP masque ses secrets dans la
  sortie `Debug`.
- L'ouverture d'une URL depuis une carte est limitée aux URL HTTP(S) avec un
  hôte et sans identifiants intégrés. Un lien refusé ne touche ni au
  presse-papiers, ni au compteur d'usage, ni à l'audit ; le message distingue
  notamment le schéma `https://` manquant. Les dialogues de connexion,
  restauration, import CSV, opération sur coffre et configuration du PIN
  n'affichent plus les erreurs internes brutes ; les échecs sont journalisés.
- `field-offset` passe de la version yanked 0.3.7 à 0.3.8 ; le SBOM est
  régénéré. Les buffers de mot de passe de connexion et le widget de robustesse
  évitent des copies en clair inutiles. Des champs d'affichage morts et des
  suppressions de lint obsolètes sont retirés, et les copies des skills
  d'agents sont maintenant contrôlées contre toute dérive.
- La phrase secrète (passphrase) d'une clé SSH n'est plus enregistrée en clair
  dans la base (#154) : elle est chiffrée avec la clé du coffre, comme la clé
  privée. Les phrases secrètes existantes sont chiffrées au premier
  déverrouillage, avant la sauvegarde automatique ; les sauvegardes antérieures
  les contiennent encore en clair (voir le guide de mise à jour). Dans
  l'éditeur, le champ est masqué (icône œil) et n'est prérempli que si l'option
  « Afficher le secret actuel dans l'éditeur » est active ; laissé vide sans
  préremplissage, il conserve la valeur enregistrée.
- `heelonvault-core` ajoute `services::ssh_passphrase` et les méthodes
  `SecretRepository::{move_secret_with_metadata, replace_metadata}` (par défaut
  « non pris en charge », à implémenter par les dépôts personnalisés).
  `SecretService::create_secret` / `update_secret` refusent des métadonnées
  contenant `ssh_passphrase` en clair (`AppError::Validation`).
- `heelonvault-core` ajoute `services::totp_entry` (analyse d'une URI
  `otpauth://` ou d'une clé base32, scellement sous la clé du coffre, calcul
  du code, paramètres d'affichage `TotpDisplay`) ; la période et le nombre de
  chiffres sont aussi rangés en clair (`totp_period`, `totp_digits`, non
  secrets) pour dessiner le compte à rebours sans ouvrir la clé.
  `PasswordMove` gagne `previous_metadata_json` et `metadata_json` :
  le déplacement d'un mot de passe réécrit ses métadonnées dans la même
  écriture et la refuse si elles ont changé entre-temps. La fonctionnalité
  `zeroize` de `totp-rs` est activée (aucune nouvelle dépendance).
- Les détails des événements d'audit (création de coffre et de secret,
  consultation, copie d'un champ, modification) sont construits avec
  `serde_json` (#161) : un titre ou un nom de coffre contenant des guillemets,
  une barre oblique inverse ou un caractère de contrôle ne produit plus de
  JSON invalide.
- `qrcode` passe de 0.14 à 0.15 (QR code d'activation TOTP, API inchangée,
  toujours sur `image` 0.25) et la dépendance de test `rstest`, inutilisée,
  est retirée avec ses dépendances transitives (#151). SBOM régénéré.
- Rafraîchissement courant des dépendances : 119 mises à jour
  semver-compatibles, dont `tokio` 1.55, `rustls` 0.23.49 et
  `libsqlite3-sys` 0.40 (SQLite embarqué inchangé en 3.54.1). `cargo audit`
  ne signale aucune advisory ; SBOM régénéré.
- `heelonvault-url-check` bascule son provider TLS de `ring` vers
  `aws-lc-rs` : rustls 0.23.48 déprécie `ring::default_provider()`
  (pas d'échange de clés post-quantique). `aws-lc-rs` était déjà embarqué
  via `reqwest` : aucune nouvelle dépendance dans le binaire.
- `deny.toml` gagne deux skips `multiple-versions` documentés
  (`windows-link`, `windows-sys`) : tokio 1.55 et rustix 1.1.7 passent en
  série 0.101 tandis que parking_lot_core et errno restent sur des séries
  plus anciennes.

---

## [3.0.0] — 2026-12-03

> Mise à jour depuis 2.1.1 : **aucune migration de la base**, vos coffres,
> réglages et sauvegardes `.hvb` sont repris tels quels. Les changements
> incompatibles ci-dessous concernent uniquement l'API de la bibliothèque
> `heelonvault-core` (développeurs) ; pour l'utilisateur, la 3.0 apporte surtout
> un nouvel aspect, décrit dans [Nouvel aspect 3.0](#nouvel-aspect-30-105).

### Changements incompatibles (API de `heelonvault-core`)

- Version majeure 3.0.0 pour tout le produit : `chrono` est retiré de l'API
  publique. `IpRateLimitStatus::locked_until` et `IpLoginAttempt::timestamp`
  (`repositories::ip_rate_limit_repository`) sont désormais des
  `time::OffsetDateTime`. Les `unsafe impl Send/Sync` superflus de
  `IpRateLimitStatus` (et leurs `#[allow(unsafe_code)]`) sont supprimés : le
  type est `Send + Sync` automatiquement.
- Nouveau trait public `services::local_time_zone::LocalTimeZone`
  (implémentations `UtcTimeZone` et `FixedOffsetTimeZone`) : la bibliothèque ne
  lit plus le fuseau local elle-même ; le binaire injecte une implémentation
  adossée à la base tz du système.

### Sécurité et dépendances

- Version retirée (« yanked ») de `pin-project-lite` remplacée : 0.2.17 →
  0.2.19 dans les deux fichiers de verrouillage. Cette dépendance indirecte
  (Tokio, Hyper, futures, gio) n'introduit aucun changement de code ;
  `cargo audit` refuse une version retirée. SBOM régénéré.
- Correction de l'avis RUSTSEC-2026-0620 (`curve25519-dalek`, multiplication
  scalaire erronée dans le backend AVX-512) : `curve25519-dalek` 5.0.0 → 5.1.0,
  tiré par `ed25519-dalek` pour la vérification des signatures de licence. Les
  builds HeelonVault n'activaient pas ce backend (toolchain stable, ni cfg
  `avx512` ni `target-cpu=native`) ; la mise à jour clôt l'avis.
- Toolchain de développement et de livraison épinglée sur Rust 1.100.0 dans les
  deux dépôts (#93), sans modification du code ; la version minimale supportée
  reste Rust 1.98 et la CI vérifie toujours séparément la compilation sous
  1.98.0. L'entrée `cargo-deny` de `[workspace.dependencies]`, inutilisée
  (l'outil est installé par la CI) et signalée par le nouveau lint Cargo
  `unused_workspace_dependencies`, est retirée ; le fichier de verrouillage ne
  change pas.
- Correction de l'avis RUSTSEC-2026-0592 (dépassement de pile dans
  `Url::origin()` sur des URL `blob:` imbriquées) : `url` 2.5.8 → 2.5.9 (et
  `form_urlencoded` 1.2.2 → 1.2.3) dans les deux fichiers de verrouillage. SBOM
  régénéré.
- Correction de l'avis RUSTSEC-2026-0543 (`chrono` non maintenu), qui bloquait
  la supply-chain planifiée depuis le 2026-11-12 : `chrono` est retiré de core,
  de l'application et de premium au profit de `time`, déjà présent dans l'arbre
  (aucune nouvelle dépendance). Les instants restent stockés et comparés en UTC,
  avec les mêmes formats persistés (RFC 3339 ; `login_attempts_ip` conserve le
  suffixe `+00:00`, désormais à largeur fixe pour que la comparaison SQL
  lexicographique suive l'ordre chronologique).
- Heure locale : l'application passe par GLib (`ui::local_time`,
  `GlibLocalTimeZone`), sûr en multi-thread et appliquant les règles d'heure
  d'été de chaque instant ; repli explicite en UTC si le fuseau est
  indisponible. Horodatage des journaux et rotation quotidienne inchangés.
- `cargo-deny` : `[graph] targets` limite l'analyse aux cibles livrées (Linux
  x86_64, Windows x86_64 GNU, macOS aarch64 conservé) et échoue toujours si
  une dépendance vulnérable ou non maintenue entre sur une cible livrée.
- `zxcvbn` 3.1.1 → 3.1.2 dans les deux fichiers de verrouillage : la nouvelle
  version ne dépend plus de `chrono`, même sur `wasm32`. `chrono` disparaît
  entièrement des fichiers de verrouillage, avec `iana-time-zone` et des crates
  `windows-*` qui n'étaient tirés que par lui ; `fancy-regex` 0.18 → 0.20 et
  `itertools` 0.14 → 0.15 suivent. L'exception temporaire de `cargo-audit` sur
  RUSTSEC-2026-0543 (`.cargo/audit.toml`) est supprimée : la version publiée ne
  porte aucune exception d'audit (#82). SBOM régénéré.
- Correction de l'avis RUSTSEC-2026-0486 : `rustix` 1.1.5 → 1.1.6 dans les deux
  fichiers de verrouillage. SBOM régénéré.
- Correction de l'avis RUSTSEC-2026-0459 (SQLite) : SQLx 0.9.1 publié sur
  crates.io (minimum requis dans core, premium et le shim), qui embarque SQLite
  3.54.1 via `libsqlite3-sys` 0.39.1. L'épinglage Git temporaire du commit SQLx
  `10462fa4414c6c7f1ed1d39bb31678e3b726878c`, utilisé pendant le développement
  de cette version, est retiré des deux dépôts et `cargo-deny` n'autorise plus
  aucune source Git (#75). SBOM régénéré.
- Nouveau test de compatibilité
  `crates/heelonvault-core/tests/release_2_1_1_compatibility.rs` : version
  SQLite embarquée ≥ 3.54.0, schéma historique figé par empreinte SHA-256,
  déchiffrement de vecteurs synthétiques fixes pour les quatre types de secrets,
  sauvegarde/restauration vers une base distincte. Les vecteurs ne sont jamais
  régénérés pour accompagner un changement de format.

### Plateformes et qualification graphique

- Périmètre de livraison : Linux en priorité, puis Windows 11. Développement et
  diffusion macOS en pause : `macos-dmg-rc.yml` n'a plus de déclencheur sur les
  tags et son job est désactivé (`if: ${{ false }}`), y compris en lancement
  manuel ; les anciens DMG ne sont pas recommandés en production. README,
  QUICKSTART, UPDATE_GUIDE et USER_GUIDE (FR et EN) mis à jour.
- Certification graphique Linux : Wayland uniquement avec
  `G_DEBUG=fatal-warnings`, via le nouveau `scripts/run-wayland-tests.sh`
  (compositeur labwc headless, sortie 1920×1600, siège d'entrée). Xvfb/X11
  retirés de la CI et du workflow de captures du guide ; X11 non certifié (#76).
  Audit détaillé : `docs/internal/GTK_BACKEND_QUALIFICATION.md`.

### Mots de passe et phrases de passe (#88)

- Éditeur de secrets : sélecteur **Mot de passe / Phrase de passe** au-dessus du
  champ, enregistré avec l'entrée, et bouton **Générer** qui ouvre un panneau
  générateur : aperçu à chasse fixe (chiffres et symboles colorés), entropie en
  bits avec le niveau ANSSI, **Régénérer** et **Utiliser**. Mot de passe :
  longueur, familles de caractères, exclusion des caractères ambigus ; phrase de
  passe : nombre de mots, langue, séparateur, majuscules, chiffres et symboles
  ajoutés. Les minimums suivent le plancher de 80 bits (et 15 caractères au
  moins, longueur à partir de laquelle l'éditeur accepte d'enregistrer un
  nouveau mot de passe). Remplacer une valeur différente demande confirmation.
  Les derniers réglages utilisés sont mémorisés par installation (jamais la
  valeur) ; la recette d'une valeur générée est enregistrée avec l'entrée et
  reprise en modification, puis abandonnée dès que la valeur est modifiée à la
  main. L'aperçu est effacé à la fermeture du panneau, après usage et au
  verrouillage ; les réglages du générateur ne déclenchent pas l'alerte «
  modifications non enregistrées ».
- Indicateur de robustesse : à partir de 20 caractères, plus de conseil «
  ajoutez des catégories » ; en mode phrase de passe, le nombre de mots remplace
  les pastilles de familles de caractères.
- Tableau de bord, barre latérale et recherche : les phrases de passe ont leur
  icône, leur liseré et une pastille **Phrase de passe** cliquable ; la section
  **Types** gagne une entrée **Phrases de passe** (**Mots de passe** n'affiche
  plus que les mots de passe classiques) ; `type:passphrase` (ou `type:phrase`)
  les liste. La corbeille affiche aussi le bon type.
- Robustesse des mots de passe enregistrés (tableau de bord, Centre de sécurité,
  éditeur) : à partir de 20 caractères, les familles de caractères ne sont plus
  exigées (NIST SP 800-63B-4, ANSSI), si bien qu'une phrase de passe longue en
  minuscules n'est plus signalée faible d'office. En contrepartie, un tel mot de
  passe avec moins de trois familles doit obtenir la note maximale de
  l'estimateur : quelques mots courants accolés (`onlylowercaseletters`) restent
  faibles. Les verdicts sous 20 caractères sont inchangés.
- Nouveau générateur configurable dans `heelonvault-core`
  (`services::password_generator`, `PasswordService::generate_from_recipe`,
  méthode par défaut) : mots de passe (longueur, familles, exclusion des
  caractères ambigus) et phrases de passe (listes BIP39 anglaise et française
  sans mots accentués, séparateur, majuscules, chiffres et symboles ajoutés). La
  politique est exprimée en entropie : toute recette sous 80 bits (plancher
  CNIL) est refusée et les réglages par défaut dépassent 100 bits (niveau « fort
  » de l'ANSSI). Tirages non biaisés depuis le générateur aléatoire du système ;
  une recette ne contient aucun secret. Seule la fonctionnalité `french` de
  `bip39`, déjà utilisée, est activée (aucune nouvelle dépendance).
- Nouveau type `models::PasswordKind` (`password` / `passphrase`), lu dans les
  métadonnées de l'entrée (`password_kind`, absent = mot de passe) : aucune
  migration, les entrées existantes et les sauvegardes 2.1.1 sont inchangées.
- Centre de sécurité : la répartition « Mots de passe : N · phrases de passe : M
  » s'affiche sous la couverture de l'analyse, un filtre **Tous les types / Mots
  de passe / Phrases de passe** complète le filtre par coffre, les phrases de
  passe portent une pastille dédiée et leurs constats (faible, réutilisée) sont
  formulés pour une phrase de passe. Côté `heelonvault-core`,
  `SecurityEntry::password_kind` et `SecurityReport::password_kind_count`
  (ajouts compatibles).

### Sauvegardes automatiques (#100)

- Nouveau module `services::auto_backup` dans `heelonvault-core` (ajouts
  compatibles), base des sauvegardes automatiques. Une sauvegarde automatique
  (`.hvba`) est chiffrée (AES-256-GCM) avec une clé de données aléatoire,
  elle-même chiffrée avec la clé de compte déverrouillée pendant la session ;
  l'en-tête, authentifié, reprend les enveloppes de la clé de compte déjà
  présentes dans la base (mot de passe maître et phrase de récupération), si
  bien qu'une sauvegarde s'ouvre avec l'un ou l'autre sans que rien de nouveau
  ne soit stocké. Un compte encore au format historique (sans clé de compte) est
  refusé, car son enveloppe contient la clé elle-même. L'export manuel `.hvb`
  reste le format portable.
- Chaque sauvegarde est écrite puis relue et vérifiée dans le dossier local,
  puis copiée dans les dossiers miroirs (par exemple un partage NAS), chaque
  copie étant relue et comparée par SHA-256. Un miroir absent (partage non
  monté) est signalé sans jamais être créé, pour ne pas remplir le disque local
  par un point de montage vide. Rétention par destination : 7 quotidiennes, 4
  hebdomadaires, 6 mensuelles ; seuls les fichiers `heelonvault-<date>.hvba`
  sont concernés.
- Contrôle de santé avant chaque sauvegarde (`PRAGMA quick_check`,
  `foreign_key_check`, version du schéma, tailles de la base et du journal WAL,
  nombre d'entrées, de coffres et de comptes) : une base qui échoue n'est pas
  sauvegardée et rien n'est supprimé, de sorte qu'une base abîmée ne peut pas
  évincer de bonnes sauvegardes. Test de restauration à la demande : la dernière
  sauvegarde est déchiffrée dans une copie temporaire, contrôlée en lecture
  seule puis effacée, sans toucher à la base active.
- Déclenchements : au déverrouillage si la dernière sauvegarde réussie a plus de
  24 h, à la fermeture si le contenu a changé (empreinte des entrées, compteurs
  de copies compris, des coffres, des comptes et des partages ; une simple
  connexion n'est pas un changement), manuellement et après un changement de mot
  de passe maître. Historique dans `backup-journal.json` (dates, noms de
  fichiers, empreintes, tailles, compteurs : aucun secret). L'instantané
  `VACUUM INTO` est désormais partagé avec l'export manuel. Aucune nouvelle
  dépendance.
- Application : les sauvegardes automatiques sont actives par défaut, dans le
  dossier `backups/` à côté de la base (par exemple
  `~/.local/share/heelonvault/backups/`). Une sauvegarde est lancée en
  arrière-plan au déverrouillage si la dernière date de plus de 24 h, et à la
  déconnexion, à la fermeture de la fenêtre ou au verrouillage (automatique
  compris) si le contenu a changé ; une autre suit chaque changement de mot de
  passe maître. Un message discret confirme la sauvegarde ou signale un échec ;
  un échec survenu à la fermeture est signalé au déverrouillage suivant. Une
  seule sauvegarde à la fois ; quitter l'application attend au plus 30 s la fin
  d'une sauvegarde en cours. Réservé aux administrateurs, comme l'export.
- Écran de connexion : **Récupérer ma base** accepte aussi les sauvegardes
  automatiques `.hvba`, avec la même phrase de récupération et le même parcours
  (nouveau mot de passe, base restaurée puis redémarrage).
- Nouvelle page **Sauvegardes** (barre latérale, section Compte,
  administrateurs) :
  - **État** : un bandeau indique l'état général (à jour, jamais sauvegardé,
    trop ancienne au-delà de 7 jours, copie miroir manquée, échec, désactivée)
    avec la date de la dernière sauvegarde vérifiée et un bouton **Sauvegarder
    maintenant**. Une pastille sur l'entrée de la barre latérale signale un
    échec, une copie miroir manquée ou une sauvegarde en retard.
  - **Destinations** : dossier local (bouton **Ouvrir**) et dossiers miroirs,
    par exemple un dossier sur un NAS. On les ajoute avec un sélecteur de
    dossier et on les retire d'un clic ; leur état (disponible, absent car
    partage non monté, inaccessible) est vérifié en arrière-plan.
  - **Planification et conservation** : deux interrupteurs (chaque jour au
    déverrouillage, à la fermeture si modifié) et la politique de conservation.
  - **Santé de la base** : intégrité, références, contenu, taille, version du
    schéma, et bouton **Tester** de restauration.
  - **Historique** : les 10 dernières sauvegardes, avec date, déclencheur,
    résultat, taille et copies miroirs.

### Nouvel aspect 3.0 (#105)

- Écran de connexion redessiné, sobre et professionnel : barre de titre gris
  clair et plate (menu de langue avec globe à gauche, nom du produit, croix de
  fermeture discrète), puis un bandeau de marque sombre (logo, « HeelonVault ·
  Coffre », promesse « Vos secrets restent chez vous. » et rappel du modèle de
  clé). Dessous, sur fond blanc, titre **Déverrouillez votre coffre** et
  sous-titre alignés à gauche. L'identifiant et le mot de passe sont regroupés
  dans une liste encadrée grise libadwaita (`EntryRow`, `PasswordEntryRow`) avec
  des libellés en casse normale à la place des étiquettes en majuscules ; l'aide
  « nom d'utilisateur, nom affiché ou adresse e-mail » passe en infobulle.
  Bouton **Déverrouiller le coffre** pleine largeur avec cadenas, puis
  **Récupérer ma base** à gauche et **Quitter** à droite en liens discrets ; la
  récupération n'est proposée qu'à la saisie des identifiants. Pied de page sous
  un filet : licence (pastille « Certifié par Heelonys » en édition
  Professionnelle, nom du titulaire en infobulle) et version. Au premier
  lancement, la fenêtre s'ouvre en 440 × 650 au lieu d'une taille
  proportionnelle à l'écran ; une taille déjà enregistrée reste utilisée. Les
  drapeaux sont remplacés par un menu **Français / English**, retraduction
  immédiate inchangée.
- Étape de double authentification, assistant de premier lancement et fenêtre de
  récupération de la base alignés sur le même modèle : champs en listes
  encadrées, conseil de robustesse du mot de passe maître sous la liste, phrase
  de récupération sur fond neutre, avertissement en bandeau ambré sans bordure.
  L'icône de l'étape de double authentification, absente sur certains systèmes,
  est remplacée par une icône embarquée.
- Fenêtre principale : barre de titre blanche et plate (titre, version en simple
  mention, licence en pastille claire), y compris dans les dialogues. Barre
  latérale sur fond gris clair, sans groupes encadrés : listes de navigation
  libadwaita, titres de section discrets, ligne sélectionnée teintée de teal.
  Les compteurs à zéro sont masqués (mots de passe faibles, doublons, coffre
  vide, et dans la barre d'état : non conformes, incomplets, jamais utilisés) au
  lieu d'afficher des pastilles rouges « 0 » ; le total reste affiché. Barre
  d'état, tri et affichage posés sur le fond, sans cadre, en contrôles segmentés
  neutres ; champ de recherche à bordure neutre ; pastilles de filtre et d'état
  neutres, l'ambre étant réservé aux chargements partiels. Les règles CSS mortes
  des feuilles concernées sont supprimées.
- Cartes des secrets : cartes blanches à fin filet neutre et ombre légère
  unique, sans le liseré coloré à gauche ; le type de secret se lit à la teinte
  de son icône. Titre en texte principal, identifiant et domaine lisibles
  (contraste d'au moins 4,5:1, opacités réduites supprimées). En grille,
  l'identifiant et le domaine gardent leur ligne même vides, si bien que
  pastilles, badges et actions sont à la même hauteur sur toutes les cartes.
  Badges en casse normale (« Robuste », « Faible »…), compteur de copies et
  coffre d'origine neutres, badge « Partagé » distinct du compteur ; la carte
  sélectionnée au clavier est entourée de teal au lieu du bleu. La vue liste
  suit les mêmes règles. Règles CSS mortes de la feuille des cartes supprimées.
- Éditeur de secrets : en-tête posé sur le fond (bouton **Retour**, titre,
  sous-titre), une seule carte blanche dont les deux colonnes sont séparées par
  un filet, sans cadres imbriqués ni bordures teal. Étiquettes de champ en casse
  normale, champs, notes, catégorie et tags au style neutre des champs de
  saisie, choix sélectionnés (type, coffre, mot de passe ou phrase de passe) en
  teal plein ; panneau générateur et avis de modification sur fond neutre.
  Profil & Sécurité : carte d'identité blanche à filet neutre au lieu du
  dégradé, pastilles à plat, ligne en lecture seule grise. Libellés courts
  passés en casse normale dans les deux langues (double authentification «
  Désactivée »/« Activée » sans emoji, coffres « Actuel »/« Cible », rôles de
  partage, « Doublon », « Admin »).
- Autres écrans : Centre de sécurité (bandeau neutre, ambre ou vert à plat selon
  l'état au lieu d'un dégradé, cartes d'indicateurs blanches, sélection teal),
  page Sauvegardes (carte d'état teintée selon l'état au lieu d'un liseré
  coloré, entrée latérale alignée sur les autres), bandeau de mise à jour (carte
  blanche sans liseré ni dégradé), console de confiance (surfaces blanches,
  badges aux couleurs sémantiques au lieu de bleus codés en dur, libellés « Free
  », « Active », « Absente » en casse normale), menus contextuels et infobulles
  (rayon unifié, police système). Feuille du mode panique, entièrement
  inutilisée, supprimée avec les autres règles mortes (menus de cartes, tiroir
  de navigation, progression du changement de clé).
- Un seul bouton **Retour**, identique partout (flèche et libellé teal, à plat)
  : Profil & Sécurité, Utilisateurs, Équipes, éditeur de secrets et étape de
  double authentification, qui affichaient jusqu'ici trois rendus différents
  (flèche dans le texte, bouton encadré dont la flèche disparaissait au
  changement de langue). Le Centre de sécurité et la page Sauvegardes, qui n'en
  avaient pas, en reçoivent un pour revenir à la liste des secrets. Les en-têtes
  de page suivent le même modèle (Retour, puis titre aligné à gauche).
- Pages **Utilisateurs** et **Équipes** (édition Professional) : le rôle
  s'affiche en pastille, traduit et en casse normale (« Admin » et « Responsable
  » en teal clair, « Utilisateur » et « Membre » en neutre, au lieu de « admin
  », « user »… en anglais) et les actions **Supprimer** et **Retirer** de chaque
  ligne deviennent des boutons plats en texte rouge au lieu d'un bouton rouge
  plein répété sur chaque ligne. Dernières règles héritées alignées sur la
  charte : cases à cocher du générateur sans dégradé, messages d'état en ligne
  aux couleurs sémantiques (un succès n'est plus en teal), règles mortes des
  cartes génériques supprimées.
- Nouveau scénario natif `native_login_scenario` (Wayland, `fatal-warnings`) :
  contrastes d'au moins 4,5:1 sur la connexion, l'étape TOTP et l'assistant,
  largeur minimale respectée, retraduction depuis le menu de langue, captures
  disponibles via `HEELONVAULT_UI_SNAPSHOT_DIR`.

- Badge de licence de l'en-tête redessiné en pastille plate à filet fin
  (24 px, sans ombre, casse de phrase) : **Free** sur fond gris neutre avec une
  pastille grise, **Premium** sur fond sarcelle très clair avec un bouclier
  validé. Il remplace le sceau sombre « CERTIFIÉ HEELONYS | CLIENT ». Une
  infobulle donne l'édition, l'état (active ou expirée), le titulaire, une
  référence masquée (`HV-…-8F4A`) et la date de validité ; un clic sur la
  pastille Premium ouvre le diagnostic de licence.

### Corrections d'interface

- Liens vers l'offre Professionnelle : **En savoir plus** (profil, édition
  Free), les invitations à passer en Pro des fenêtres Utilisateurs et Équipes,
  et **Passer à la licence Pro** du diagnostic de licence ouvrent désormais le
  site HeelonVault, <https://heelonvault.heelonys.fr>. L'ancienne page du site
  Heelonys n'existe plus et le diagnostic ouvrait l'accueil de ce site. Sous
  Windows, ces liens n'ouvraient pas du tout le navigateur ; ils passent
  désormais par le même mécanisme que l'aide et les sites des secrets.
- Éditeur : l'indication du type **Document** annonçait un import et un
  chiffrement du fichier « dans une étape suivante » ; elle dit désormais que
  seul le chemin est enregistré, sans import ni chiffrement du document.
  Accent manquant corrigé dans le sous-titre « renseignez les champs associés ».
- Recherche : la barre de recherche pleine largeur, au-dessus de la barre
  latérale et des secrets, est remplacée par une barre compacte en tête du
  panneau des secrets, au plus près des résultats qu'elle filtre ; la barre
  latérale occupe désormais toute la hauteur de la fenêtre. Le bouton
  **MultiCoffre** devient un choix de portée **Ce coffre | Tous les coffres**
  accolé au champ, et le texte du champ rappelle la portée (« Rechercher dans
  ce coffre » ou « … dans tous les coffres »). Quand rien ne correspond dans le
  coffre, **Chercher dans tous les coffres** élargit la recherche en un clic.
  `Échap` vide la recherche et rend le clavier à la liste ; `Ctrl+F` ramène à
  la liste depuis une autre page (Profil, Corbeille…) avant de placer le
  curseur dans la recherche.
- Création d'un secret : la petite icône **+** de la barre d'en-tête, à l'écart
  des secrets, laisse place à un bouton **Nouveau secret** bien visible en haut
  à droite du panneau des secrets, à côté de la recherche. Un coffre vide
  propose directement **Créer un secret**, et le raccourci `Ctrl+N` ouvre
  l'éditeur depuis n'importe quelle page (les modifications en cours sont
  protégées comme pour toute navigation). Sur un coffre partagé où vous n'êtes
  pas administrateur, le bouton est grisé et son infobulle explique pourquoi, au
  lieu d'un refus après le clic. Le titre d'un coffre devenu inaccessible ne
  redevient plus « Aucun secret » après un changement de langue.
- Corbeille : elle n'est plus une icône de la barre d'en-tête ouvrant une
  fenêtre séparée, mais une entrée **Corbeille** de la barre latérale, sous les
  catégories, qui s'ouvre dans le panneau principal comme Sauvegardes, Profil,
  Utilisateurs ou Équipes (bouton **Retour** commun). Un compteur indique le
  nombre de secrets en attente. Chaque ligne affiche l'icône et le type du
  secret, l'identifiant, le coffre où il sera restauré et la date de
  suppression à l'heure locale (et non plus en UTC brut). **Restaurer** et
  **Supprimer définitivement** confirment par une notification ; la
  suppression définitive et **Vider la corbeille** demandent une confirmation
  dont le bouton par défaut est **Annuler**. Après la suppression d'un secret,
  la notification propose **Voir la corbeille**. Chaque action revérifie
  l'accès au coffre.
- Notifications : le texte de toutes les notifications était illisible (encre
  sur fond encre) et un bouton d'action, comme **Voir la corbeille**, s'affichait
  blanc sur blanc : des règles génériques du thème (titres, boutons texte)
  l'emportaient sur celles des notifications. Toutes les notifications suivent
  désormais la même charte (fond encre, texte blanc, bouton pastille blanc
  translucide), y compris au survol, à l'appui et à l'état désactivé. Leur texte
  est affiché tel quel : un nom contenant `&` ou `<` (par exemple « R&D »)
  donnait une notification vide.
- Corbeille : **Vider la corbeille** ne vidait que le premier coffre alors que
  la liste montrait les secrets supprimés de tous vos coffres ; les secrets des
  autres coffres restaient en place malgré la confirmation. Tous les coffres
  affichés sont désormais vidés.

- Tableau de bord : la vue **liste** devient la vue par défaut (un choix déjà
  enregistré, grille ou liste, est conservé). Le nombre de copies de chaque
  secret, masqué jusqu'ici en vue liste, y est affiché en premier badge, aligné
  d'une ligne à l'autre ; le badge (icône de copie et nombre, au lieu de « ↗ »)
  indique « Copié N fois » en infobulle et se met à jour à chaque copie. Le tri
  par défaut, qui classait déjà les secrets du plus copié au moins copié, est
  présenté comme tel : le bouton « Trier par récence », trompeur, devient «
  Trier par nombre de copies » avec une icône de copie. L'ordre reste stable
  pendant les copies et se met à jour au rechargement.
- Tableau de bord, vue grille : cartes revues. Le titre, l'information que l'on
  cherche du regard, passe sur deux lignes au lieu d'être coupé après quelques
  lettres (titre complet en infobulle), à côté de l'icône du type. Le compteur
  de copies passe en haut à droite de l'en-tête, toujours visible : il était le
  dernier badge d'une rangée qui ne passait jamais à la ligne, noyé ou rogné.
  Deux badges d'état au plus sont affichés, les plus à risque d'abord (faible,
  doublon, incomplet, puis robuste, partagé, accès santé) ; les autres sont
  regroupés dans « +N » avec leurs noms en infobulle, si bien qu'une carte
  chargée n'élargit plus toute la grille. Toutes les cartes d'une grille ont la
  même taille, les actions sont alignées en bas à droite, et le coffre d'origine
  d'une recherche multi-coffres est une ligne d'information avec une icône de
  coffre (l'emoji, affiché comme un carré sur certains systèmes, disparaît ;
  simple libellé en vue liste).
- Tableau de bord : les deux lignes de texte au-dessus des secrets (« Coffre
  chargé… » et « 4/4 entrées chargées affichées · Tous les types · Audit : Tous
  · Sans recherche ») sont remplacées par des pastilles, affichées seulement
  quand elles apportent une information. Une pastille d'état n'apparaît qu'en
  cas de chargement en cours, partiel (« Partiel · 1/2 coffres », en orange,
  avec le bouton Réessayer) ou indisponible, et en mode MultiCoffre ; la phrase
  explicative complète reste disponible en infobulle. Quand un filtre est actif,
  un compteur « affichées/chargées » et une pastille par filtre (type, audit,
  recherche) apparaissent ; un clic sur une pastille retire ce filtre, « Tout
  effacer » les retire tous. Sans filtre ni anomalie, aucune ligne n'est
  affichée.
- Tableau de bord : la catégorie et les tags apparaissent en pastilles sur les
  cartes (catégorie et trois tags en grille, catégorie et compteur « +N » en
  liste pour préserver l'alignement des colonnes ; les tags masqués sont listés
  dans l'infobulle). Un clic sur une pastille remplit la recherche avec la
  requête correspondante (`category:…`, `tag:…`) ; un double-clic sur une
  pastille n'ouvre pas l'éditeur.
- Éditeur de secrets, catégorie et tags : les deux lignes de saisie libre
  deviennent une seule ligne de pastilles. Catégorie unique et jusqu'à 5 tags
  (limite stricte, compteur « 2/5 ») ; Entrée, Tab ou une virgule transforment
  la saisie en pastille, la croix ou Retour arrière la retirent. Les catégories
  et tags déjà utilisés dans les coffres affichés sont proposés pendant la
  saisie (les plus utilisés d'abord) ; une saisie qui ne diffère que par la
  casse ou les accents reprend l'orthographe existante, sans doublon. Un bouton
  « ? » explique leur usage. Format d'enregistrement inchangé (aucune migration)
  ; un secret qui a déjà plus de 5 tags les conserve tous.
- Barre latérale : la section « Catégories », qui filtre les types de secret,
  s'appelle désormais « Types » (« Tous les types »), pour ne plus la confondre
  avec le champ Catégorie.
- Éditeur de secrets, contrôle d'URL : les quatre lignes de texte permanentes
  sous le champ URL sont remplacées par une seule ligne compacte, masquée sans
  URL. Une pastille colorée avec icône résume le diagnostic local (HTTPS, HTTP
  non chiffré, hôte interne, URL invalide…) ; une seconde pastille n'apparaît
  qu'au contrôle en ligne (indicateur de progression, puis « TLS valide », «
  Échec TLS » ou « État inconnu »). Le bouton « Vérifier » n'est affiché que si
  le contrôle est possible ; les explications détaillées passent dans les
  infobulles et dans un popover ⓘ. Un résultat obtenu reste affiché quand on
  revient sur le secret, tant que l'hôte vérifié (protocole, domaine, port) ne
  change pas ; un autre hôte repart d'une barre vierge. Ces résultats restent en
  mémoire pour la session uniquement (jamais enregistrés) et sont effacés au
  verrouillage et à la déconnexion. Consentement par contrôle, annulation d'un
  contrôle en cours à la modification et libellés inchangés sur le fond ;
  retraduction à chaud ajoutée.
- Historique des connexions : la date suit la langue de l'interface (clés
  `login-history-date-*` et `month-*`, jusque-là inutilisées) au lieu de noms de
  mois français codés en dur, et l'heure est convertie dans le fuseau local avec
  le décalage en vigueur à cette date.
- Rapport de rejets d'import CSV : horodatage en UTC explicite (`Z`) dans le nom
  du fichier et l'en-tête, la bibliothèque ne pouvant pas lire le fuseau local
  de façon sûre.
- Liste des secrets : les succès et échecs de chargement obsolètes sont rejetés
  après une nouvelle demande ou un verrouillage. Le rechargement efface les
  anciennes lignes, actions et compteurs. MultiCoffre distingue résultats
  complets, partiels, indisponibles et vides, compte les coffres inaccessibles
  et les entrées illisibles, et propose de réessayer. Un résumé actualisé
  indique les entrées affichées/chargées et les filtres de type, d'audit et de
  recherche ; les compteurs d'audit portent uniquement sur les entrées chargées.
- Éditeur de secrets : indication des modifications non enregistrées et
  confirmation continuer/abandonner avant Retour, Annuler, navigation latérale,
  ouverture d'un autre éditeur ou fermeture. Ctrl+S conserve la validation et la
  garde d'enregistrement existantes. Le chargement initial ne peut plus écraser
  une saisie ; le verrouillage abandonne le brouillon et invalide les retours UI
  tardifs. Aucun brouillon enregistré sur disque.
- Éditeur de secrets : pendant un enregistrement ou une suppression, le
  formulaire et les boutons restent désactivés jusqu'au résultat (garde RAII
  dans le nouveau module `operation.rs`) ; l'ouverture d'un autre éditeur
  pendant l'opération est refusée avec un message explicite. En cas d'échec, le
  formulaire est réactivé pour correction ou nouvel essai.
- Badge PIN : le bouton PIN de l'en-tête et la section Profil & Sécurité (dont
  la coche du récapitul des protections) se mettent à jour ensemble, y compris à
  l'expiration du cache, via un canal unique `refresh_pin_state`.
- Message de fermeture de fenêtre pendant une opération généralisé (« opération
  sur les données »), nouvelle chaîne traduite `add-edit-operation-in-progress`
  (FR/EN).

---

## [2.1.1] — 2026-10-25

### Documentation utilisateur

- Guide utilisateur entièrement réorganisé par tâches en français et en anglais
  ; procédures de récupération, sauvegarde et limites des éditions clarifiées.
- Captures bilingues actualisées depuis les widgets de production avec données
  fictives ; anciennes images retirées. Génération isolée, provenance et
  empreintes des images, contrôle léger en CI et vérification de fraîcheur avant
  publication.

### Finition de l'interface

- Éditeur de mots de passe : l'encart « Le champ mot de passe est vide par
  défaut… » apparaît uniquement en modification lorsque le préremplissage du mot
  de passe actuel est désactivé dans le profil ; il est absent lorsque cette
  option est activée, ainsi qu'en création.

- Actions principales en teal profond, angles arrondis et relief discret ;
  actions secondaires claires et bordées, commandes utilitaires teintées au
  survol et actions destructives rouges. Connexion, déverrouillage PIN et
  notification de version partagent le même langage visuel ; les pilules restent
  réservées aux sélecteurs.
- Popovers : un seul panneau avec bordure et ombre, sans cadres répétés autour
  des conteneurs internes. Lignes de menu espacées, séparateurs discrets, focus
  clavier visible et couleur destructive préservée au survol.
- Cartes de secrets immobiles au survol et bordures de largeur constante, y
  compris à la sélection : titres et actions ne se décalent plus. Commandes de
  copie plus lisibles.
- Sélecteurs de vue et de tri allégés : surface commune sobre, option active
  claire avec soulignement teal, distincte du simple survol. Conservation des
  composants GTK, icônes embarquées et dimensions logiques pour Linux, Windows
  et macOS.
- Tests GTK natifs des états repos/survol/appui/focus/désactivation, de la
  stabilité géométrique et des petites fenêtres ; captures optionnelles pour la
  recette visuelle et HiDPI.
- Contrastes corrigés sur les commandes contextuelles : identité connectée en
  texte sombre sur fond clair dans l'en-tête, retour de l'éditeur en blanc sur
  teal, suppression en blanc sur rouge. Vérification du contraste des libellés
  et icônes dans les états interactifs.

### Recherche et clavier

- Les flèches et raccourcis d'édition ne sont plus interceptés par la liste des
  secrets quand le focus est dans la recherche ou un autre champ (éditeur,
  notes, profil, mot de passe, réglage numérique). Une carte restée sélectionnée
  ne peut plus détourner `Ctrl+C` vers la copie d'un secret.
- `Ctrl+F` (`Cmd+F` sur macOS) sélectionne la recherche existante. `Entrée`
  applique immédiatement la saisie et place le focus sur le premier résultat
  visible ; sans résultat, le focus reste dans la recherche. Navigation entre
  cartes limitée aux résultats visibles, aide clavier traduite et tests GTK
  natifs de non-régression.

### Centre de sécurité

- Diagnostic automatique en arrière-plan dès la connexion et après
  déverrouillage par PIN, puis après les changements de secrets, corbeille,
  import, coffres et accès d'équipe effectués dans l'application. Le badge ne
  nécessite plus d'ouvrir le Centre.
- États explicites : actualisation, nombre d'éléments concernés, zéro uniquement
  après analyse complète sans constat, résultat indisponible ou
  erreur/couverture incomplète. Infobulles traduites ; aucune absence de bilan
  présentée comme un état sain.
- Demandes rapprochées regroupées ; consultation du dernier bilan sans analyse
  redondante. Quitter la page n'annule plus le calcul ; verrouillage/déconnexion
  annulent les analyses programmées ou en cours et empêchent les résultats
  tardifs.
- Tests GTK avec SQLite réel : analyse hors page,
  création/suppression/restauration, regroupement des demandes, navigation,
  bilan incomplet, erreur et verrouillage.

### Notifications de mise à jour

- Vérification optionnelle des versions stables publiées sur le dépôt GitHub
  officiel, en arrière-plan au démarrage et au plus une fois toutes les 24
  heures. Aucun appel avant consentement, enregistré pour chaque utilisateur du
  système d'exploitation ; contrôle manuel disponible même si l'automatisme est
  désactivé.
- Bandeau non bloquant aux couleurs HeelonVault : consentement initial,
  découverte des nouveautés/téléchargements et report à plus tard. Panneau dédié
  dans Profil & Sécurité, version installée, progression et états explicites
  hors ligne ou en cas d'erreur de configuration, en français et en anglais.
- Aucun téléchargement ni installation automatique, aucune donnée de coffre, de
  compte ou de licence envoyée. Délai réseau et taille de réponse bornés,
  redirections refusées et liens limités au dépôt officiel. Aucune promesse de
  sécurité ou d'authenticité des paquets fondée sur la simple présence d'une
  version.
- Tests de comparaison semver, consentement, persistance, erreurs HTTP,
  dépassement de taille, délai réseau et parcours GTK avec résultats simulés.

### Corrections

- Windows : l'application ne plante plus quand une copie sensible expire (mot de
  passe après 20 s, phrase de récupération après 60 s), ni au verrouillage
  pendant le décompte. Le presse-papiers est vidé sans aucun format au lieu de
  recevoir un texte vide, que GTK convertissait en déréférençant un pointeur
  nul.
- Rapport d'audit PDF (édition Professional) : le mot de passe `heelonvault`
  ouvre de nouveau le document. Depuis la 2.0.0, son chiffrement combinait
  SHA-256 avec un format qui impose MD5, et aucun lecteur PDF ne pouvait
  l'ouvrir. Il utilise désormais le chiffrement standard AES-256 (PDF 2.0), avec
  les mêmes restrictions d'édition.

### Sécurité et dépendances

- Correction des avis RUSTSEC-2026-0381, 0382, 0383 et 0385 dans les deux
  fichiers de verrouillage : `ctutils` 0.4.5, `rustls-webpki` 0.103.16,
  `webpki-root-certs` et `webpki-roots` 1.0.11. Les correctifs concernent les
  opérations à temps constant et le rejet des chaînes de certificats emSign
  révoquées ; aucun avis ignoré.
- Actualisation des dépendances compatibles, notamment Tokio 1.54.1, UUID
  1.29.0, ICU 2.4.0 et webbrowser 1.2.5 ; migration de la dépendance de test
  `rstest` vers 0.28.0.
- `crypto-common` 0.1.7 impose `generic-array` 0.14.7 sur la branche historique
  utilisée par SQLx. `matchit` reste en 0.8.4, version exacte imposée par Axum ;
  aucune contrainte upstream contournée.
- Contrôle de sécurité du code (`cargo clippy-secure`) sans erreur et désormais
  imposé en CI : les tests et le script de build n'utilisent plus `unwrap`,
  `expect` ni `panic!` et échouent avec une erreur contextualisée. Les
  exceptions restantes se limitent aux expansions de macros tierces
  (`#[tokio::test]`, `static_loader!`) et sont justifiées sur place.
- Versions Core, App, vérificateur d'URL et Premium alignées. SBOM et inventaire
  des licences actualisés.
- Aucun changement de l'API publique, du schéma de base, des formats chiffrés,
  des sauvegardes ou des rapports signés. Rust minimum inchangé.

---

## [2.1.0] — 2026-10-18

### Centre de sécurité

- Centre de sécurité Community : analyse locale multi-coffres, regroupement des
  mots de passe réutilisés, diagnostic de robustesse partagé, expiration à 30
  jours, données invalides et alertes URL. Les résultats distinguent éléments
  concernés et constats, avec couverture incomplète explicite.
- Page GTK native : cartes filtrantes, sélection de coffre, constats priorisés
  et dépliables, affichage progressif par 50. L'ouverture d'un élément revérifie
  l'accès au coffre ; le retour de l'éditeur actualise le diagnostic.
- Estimateur commun basé sur zxcvbn pour les diagnostics des mots de passe
  stockés et la jauge. Tokens API, clés SSH et documents exclus des contrôles de
  robustesse/réutilisation. Politique d'acceptation du mot de passe maître
  inchangée.
- Contrôle local du format/protocole des URL dans l'éditeur. Chaque contrôle
  DNS/TLS en ligne requiert un consentement explicite et contacte uniquement un
  hôte public validé, sans chemin, paramètres, identifiants ni requête HTTP. Un
  certificat valide ne garantit pas la fiabilité du site ; aucun fournisseur de
  réputation activé.
- Crate interne non publiée `heelonvault-url-check`. Core reste sans réseau.
  Aucune migration de base ni modification des formats chiffrés/de sauvegarde ;
  ajouts à l'API publique Core compatibles avec semver.
- Tests de diagnostic, SQLite réel avec droits/révocation, fixtures TLS et
  recette GTK native. Le verrouillage annule l'analyse, invalide les résultats
  tardifs et efface l'éditeur et la vue de diagnostic.

### Profil & Sécurité

- **Correctif de sécurité.** Sans licence Professional, un administrateur
  pouvait ouvrir la gestion des utilisateurs et des équipes depuis le profil (la
  barre latérale, elle, vérifiait la licence). Les droits viennent désormais
  d'une source unique (édition issue de la licence × rôle) : les pages
  Utilisateurs et Équipes ne sont plus construites sans licence, et les services
  Premium refusent eux-mêmes les opérations qui accordent un accès. Les
  révocations restent possibles.
- **Correctif.** Le changement de mot de passe maître supprimait les espaces en
  début et fin de saisie, contrairement à l'écran de connexion : un mot de passe
  se terminant par une espace pouvait devenir impossible à saisir. Les mots de
  passe sont désormais utilisés tels quels, et la longueur minimale (16
  caractères) est vérifiée avant l'envoi.
- Refonte de la page : une colonne lue de haut en bas, une ligne par réglage.
  En-tête « Protection du compte » (2FA, code PIN, verrouillage automatique),
  puis Compte, Connexion et protection, Session, Préférences, Données et
  Administration. Un seul bouton principal par action ; les actions complexes se
  déplient sur place.
- Langue appliquée dès sa sélection ; mot de passe actuel demandé seulement si
  l'adresse e-mail change ; « Jamais » pour le verrouillage automatique confirmé
  avant d'être appliqué ; export `.hvb` affiché aux seuls administrateurs, qui
  sont les seuls à pouvoir l'utiliser.
- En édition Community, un administrateur voit ce qu'apporte la licence
  Professional, sans aucune action menant à ces fonctions.
- Texte d'aide de l'assistant initial corrigé : « 12 caractères et 4 catégories,
  ou 14 caractères et 3 catégories ».

### Interface

- Identité visuelle affinée : palette unifiée autour du teal HeelonVault,
  couleurs de sens distinctes (succès, avertissement, danger, information) et
  échelle d'arrondis harmonisée. Un avertissement n'emprunte plus la couleur de
  la marque.
- Profondeur et finition : ombres douces sur deux niveaux pour les cartes et
  panneaux, transitions courtes au survol, anneau de focus visible uniquement à
  la navigation clavier.
- Jeu d'icônes HeelonVault intégré à l'application : rendu identique sur Linux,
  Windows et macOS, quel que soit le thème système.
- Barre latérale : élément actif signalé par une barre d'accent ; entrée «
  Centre de sécurité » avec icône, compteur d'éléments à examiner et pastille «
  Nouveau » jusqu'à la première ouverture. La sélection suit la couleur de la
  marque plutôt que l'accent du système.
- Centre de sécurité : bouclier coloré selon l'état de la dernière analyse,
  cartes avec icône et compteur, constats avec icône et étiquettes de gravité.
  Badges de la liste alignés sur la même échelle (« Faible » en rouge, « Doublon
  » en ambre).
- Textes français entièrement accentués et corrigés.

---

## [2.0.2] — Livrée avec la 2.1.0

> Pas de publication séparée : ces corrections sont livrées avec la 2.1.0.
> Aucune modification de l'API publique, du schéma de base de données ou des
> formats de sauvegarde.

### Dépendances et chaîne d'approvisionnement

- Toolchain de développement et de livraison épinglée sur Rust 1.99.1 dans les
  deux dépôts. La version minimale supportée reste Rust 1.98 ; la CI vérifie
  séparément la compilation de toutes les cibles et fonctionnalités sous 1.98.0.
- `rustls` mis à jour en 0.23.46 et `quinn-proto` en 0.11.19 dans les deux
  graphes Cargo : correction des avis RUSTSEC-2026-0338, 0340, 0343 et 0346 à
  0349, sans liste d'exclusion.
- Dépendances compatibles actualisées, puis migration BIP39 2.2.2 vers 3.0.0.
  Des vecteurs connus et une sauvegarde chiffrée avec son vérificateur, figés
  avant migration, protègent la compatibilité des phrases de récupération
  existantes. Aucun changement du format de sauvegarde ou de l'API publique.
- CI : actions GitHub et outils actualisés ; audits des deux fichiers de
  verrouillage, contrôles Premium avec toutes ses fonctionnalités et
  avertissements supply-chain bloquants. Le contrôle utilise les outils natifs
  plutôt qu'un conteneur nécessitant sa propre installation Rust.
- SBOM régénéré et reproductibilité vérifiée ; plan et résultats dans la
  documentation interne.

### Installation système Linux (`scripts/install.sh`)

- Mise à jour transactionnelle : la nouvelle version est préparée dans
  `/opt/heelonvault.new` puis échangée avec l'installation courante ; toute
  erreur après l'échange restaure automatiquement la version précédente. Les
  dépendances système sont installées avant toute modification.
- Refus d'un binaire périmé (version différente des sources ou plus ancien qu'un
  fichier source modifié depuis le build) ; le binaire le plus récent entre
  `target/release` et la racine du dépôt est retenu, `HEELONVAULT_BINARY` permet
  d'en indiquer un autre (utile avec `CARGO_TARGET_DIR`).
- Refus de mettre à jour pendant que HeelonVault est ouvert.
- Sauvegardes cohérentes (`sqlite3 .backup`) avec contrôle d'intégrité, au lieu
  d'une copie brute du fichier ; `sqlite3` ajouté aux dépendances Ubuntu/Debian.
- Le profil actuel (Personnel ou Entreprise) est proposé par défaut ; la version
  installée et la nouvelle sont affichées (fichier `/opt/heelonvault/VERSION`).
- `heelonvault --version` affiche la version et quitte, sans démarrer
  l'application.

---

## [2.0.1] — 2026-10-02

> Version corrective : aucune modification de l'API publique de
> `heelonvault-core` ni du schéma de base de données.

### Correctifs

- AppImage Linux : la base de données et les journaux étaient créés dans `data/`
  et `logs/` du dossier de lancement (le nom de la base,
  `heelonvault-rust-dev.db`, était celui du mode développement). Le lanceur
  utilise désormais `~/.local/share/heelonvault/heelonvault-rust.db` et
  `~/.local/state/heelonvault/logs/`, comme l'installation système. Au premier
  lancement, une base créée par l'AppImage 2.0.0 (dossier de lancement ou
  dossier personnel) est copiée vers ce nouvel emplacement ; l'original est
  conservé.
- Les types de secret (Mot de passe, Token API, Clé SSH, Document sécurisé)
  s'affichaient sous forme de clé technique (`secret-type-…`) dans la liste et
  la corbeille : les traductions manquaient.

### Interface — plus aucun texte figé dans le code

- Tous les textes de l'interface passent par les catalogues de traduction FR/EN
  : console de confiance et menu « Certifier & Exporter », messages des rapports
  d'audit signés, indicateur de robustesse du mot de passe, connexion Pro Santé
  Connect, badge et sceau de licence, états vides de la liste, éditeur, aperçu
  d'import CSV, badge PIN, rôles des coffres partagés. Ils suivent le changement
  de langue sans redémarrage, y compris le badge de licence et le menu de
  certification.
- Le badge de licence n'est plus transmis sous forme de texte puis analysé pour
  retrouver le nom du client : il est rendu dans la langue active au moment de
  l'affichage.
- Nouveaux tests : les catalogues FR et EN définissent les mêmes clés, et toute
  clé utilisée par l'interface existe dans les deux.

### Licence

- `heelonvault-premium` est déclaré propriétaire
  (`LicenseRef-Heelonys-Proprietary`) au lieu d'Apache-2.0, ce qui se reflète
  dans le SBOM et l'inventaire des licences tierces. Son code peut être ouvert
  en lecture aux équipes sécurité d'un client pour audit, sous accord de
  confidentialité ; la documentation le précise.

### Documentation

- Nouveau guide « Installation et démarrage rapide » destiné aux utilisateurs
  (paquets MSI, DMG, AppImage, vérification SHA-256, premier lancement,
  emplacement des données, licence, désinstallation). L'ancien contenu
  développeur est déplacé dans `docs/internal/DEVELOPMENT*.md`.
- La documentation réservée aux mainteneurs (développement, livraison, packaging
  Windows, plan CI, spécifications, charte graphique, recette manuelle) est
  regroupée dans `docs/internal/`, qui n'est pas publié sur le site de
  documentation.
- Guide de mise à jour réécrit (mise à jour des paquets, installation système
  Linux, retour arrière, migration depuis la version Python). Architecture,
  sécurité, README et guide de contribution alignés sur le code actuel ; numéros
  de version retirés des documents.
- Les captures d'écran du guide utilisateur sont de nouveau affichées
  (`docs/images/user-guide/`).
- Lien vers le SBOM signé corrigé : il est publié sur les releases GitHub.
- Page Premium et guides : la connexion Pro Santé Connect est présentée comme en
  cours de développement (l'identité est vérifiée, la liaison à un compte local
  n'est pas encore disponible).

### Nettoyage du dépôt

- Supprimés : `scripts/run.sh` (remplacé par le lanceur généré par
  l'installation système et par `scripts/run-dev.sh`), le dossier `tests/`
  racine (copies obsolètes de tests vivant dans `crates/`, jamais compilées),
  `scripts/create-github-issues-1.1.0.sh`, et le module `LicenseStatusWidget`
  jamais utilisé.

---

## [2.0.0] — 2026-10-02

> Version stable. Elle succède à la pré-version
> [1.2.0-rc.1](#120-rc1--2026-09-01), dont elle reprend l'intégralité du
> contenu, plus les changements ci-dessous. La numérotation passe en 2.0.0 parce
> que l'API publique de la crate `heelonvault-core` publiée sur crates.io n'est
> plus compatible avec la 1.1.0 (voir « Changements incompatibles ») ; le
> produit, la crate et `heelonvault-premium` partagent le même numéro de
> version.

### Sécurité — plus aucun secret en clair conservé par l'interface

- La liste des secrets ne garde plus les mots de passe déchiffrés en mémoire.
  Auparavant, chaque rafraîchissement déchiffrait tout le coffre et conservait
  les valeurs en clair (`String` jamais effacées) dans les données d'affichage
  et dans le handler de copie de chaque carte, pendant toute la session.
- Au chargement, chaque valeur n'est déchiffrée que le temps de calculer la
  robustesse et une empreinte SHA-256 pour la détection des doublons, dans le
  thread de chargement ; le clair reste dans un `SecretBox` (effacé à la
  libération) et les empreintes ne quittent jamais ce thread. Seuls des booléens
  (`has_secret`, `is_weak`, `is_duplicate`) parviennent à l'interface.
- **Copie à la demande** : copier un mot de passe (bouton ou `Ctrl+C`) rouvre le
  coffre (`open_vault_for_user`, donc revérification des droits : un partage
  révoqué n'est plus copiable), déchiffre ce seul secret, le copie puis
  l'efface. Le bouton est désactivé pendant l'opération (anti double-clic, y
  compris au clavier) ; un message s'affiche si la session est verrouillée ou si
  la copie échoue.
- La copie de la clé maître transmise au chargement est désormais effacée
  (`Zeroizing`).
- **Indicateur d'exposition du presse-papiers** dans la barre d'en-tête : icône
  de presse-papiers entourée d'un anneau ambré qui se consume pendant le délai
  d'effacement réel (20 s pour un mot de passe ou un login, 60 s pour la phrase
  de récupération). L'infobulle indique ce qui est exposé (mot de passe,
  identifiant, phrase de récupération) et le compte à rebours ; au repos : «
  Aucun secret exposé par HeelonVault ». Un clic efface le presse-papiers
  immédiatement. L'indicateur ne prétend jamais qu'aucun secret n'est en
  mémoire.
- Un verrouillage (manuel, automatique ou déconnexion) survenant pendant le
  déchiffrement d'une copie à la demande n'envoie plus le mot de passe dans le
  presse-papiers après coup : la session est revérifiée au retour du
  déchiffrement, et le message « Session verrouillée » s'affiche.
- Si une autre application remplace le presse-papiers, la valeur sensible
  détenue par HeelonVault est effacée aussitôt au lieu d'attendre la fin du
  délai.
- La bascule cartes/liste reconstruit les widgets depuis le dernier chargement
  (métadonnées uniquement) : plus de requête ni de déchiffrement, plus d'écran «
  Chargement ». Les compteurs d'utilisation incrémentés depuis le chargement
  sont conservés.

### UX — affichage liste, premier lancement et aide en ligne

- **Affichage en cartes ou en liste** : deux boutons dans la barre d'état de la
  liste basculent entre la grille de cartes et une liste compacte à colonnes
  alignées (type, titre, login, domaine, badges essentiels, actions rapides).
  Filtre, tri, recherche, compteurs et raccourcis clavier inchangés ; la bascule
  est instantanée (pas de rechargement). Le choix est persisté dans
  `ui_view_preferences.json` (préférence d'installation).
- **Premier lancement** : après l'assistant d'initialisation, l'application
  revient à l'écran de connexion au lieu de se fermer ; l'identifiant créé y est
  pré-rempli et le message « Compte créé, connectez-vous. » s'affiche. Aucune
  session n'est ouverte implicitement : la clé de compte issue du bootstrap est
  effacée de la mémoire.
- **Aide en ligne** : bouton « ? » dans la barre d'en-tête
  ouvrant <https://doc.heelonvault.heelonys.fr> (infobulle traduite FR/EN).
- **Cartes de secrets** : login et domaine sur deux lignes avec icônes.

### Correctifs

- Bootstrap : la fermeture de l'assistant après une initialisation réussie était
  interprétée comme une annulation et quittait l'application (drapeau d'état non
  partagé avec le handler `close_request`).
- Le bouton de tri actif est de nouveau mis en évidence (classe CSS
  `vault-secret-sort-button-active` jamais appliquée).
- Cartes : le texte login/domaine n'est plus décalé de 4 px par rapport à son
  icône.
- Cartes : en anglais, un mot de passe faible s'affichait avec le badge vert «
  robuste » (couleur déduite du libellé français). La robustesse est désormais
  un booléen, traduit uniquement à l'affichage ; badges « Santé », « Incomplet
  », « Partagé » et infobulles des actions rapides traduits FR/EN.

### Changements incompatibles — API de la crate `heelonvault-core`

Relevés par `cargo-semver-checks` par rapport à la 1.1.0 publiée sur crates.io.
Ils ne concernent que le code qui utilise la crate ; l'application et les bases
existantes ne sont pas touchées (aucune migration depuis 1.2.0-rc.1).

- Supprimés : `admin_service::bootstrap_first_admin`,
  `user_service::{MasterKeyRotationPolicy, MasterKeyRotationRequest,
  MasterKeyRotationReport, RotationValidationMode}` ; méthodes
  `BackupService::{export_backup, import_backup}` et
  `UserService::rotate_master_key_hardened` retirées ou modifiées.
- Nouvelles méthodes obligatoires sur des traits publics : `UserRepository`
  (enveloppe et vérificateur de la phrase de récupération),
  `VaultRepository::create_vault_with_envelope`,
  `SecretService::{record_viewed, record_field_copy}`,
  `UserService::{upgrade_legacy_credentials, account_needs_recovery_key}`,
  `BackupService::{build_recovery_verifier, verify_recovery_phrase}`.
- `BackupApplicationServiceImpl::new` prend un paramètre de plus ;
  `BootstrapResult` gagne le champ `recovery_phrase`.
- Nouvelles variantes :
  `AuditAction::{SecretViewed, SecretPasswordCopied, SecretFieldCopied}`,
  `AppError::{Recovery, SingleAccountVault}`.
- `AppError`, `AccessDeniedReason`, `RecoveryFailure` et `AuditAction` sont
  désormais `#[non_exhaustive]` : un `match` hors de la crate doit prévoir un
  bras `_`. En contrepartie, l'ajout d'une variante ne sera plus un changement
  incompatible.

### Infrastructure — garde-fous de version

- CI : `cargo-semver-checks` compare l'API de `heelonvault-core` à la dernière
  version publiée sur crates.io et échoue si une rupture n'est pas accompagnée
  d'une version majeure.
- CI : `cargo publish --dry-run -p heelonvault-core` vérifie que la crate se
  construit seule, hors du workspace.
- Test `release_consistency` : `heelonvault-core`, `heelonvault-app` et
  `heelonvault-premium` doivent porter la même version, et premium doit dépendre
  de cette version de `heelonvault-core`.
- Procédure de livraison documentée dans [RELEASING.md](internal/RELEASING.md).

---

## [1.2.0-rc.1] — 2026-09-01

> Note release: `v1.1.0` (et `v1.1.0-rc.1`) est figée. Les changements
> ci-dessous appartiennent au périmètre de `v1.2.0`.

### Infrastructure — MSRV Rust 1.96 → 1.98

- `rust-version` aligné à `1.98` sur les 4 membres du workspace
  (`heelonvault-core`, `heelonvault-app`, `sqlx-shim`, `heelonvault-premium`).
- `rust-toolchain.toml` (core et premium) confirmé sur `1.98.0`.
- Documentation (README FR/EN, runbook packaging Windows) synchronisée sur Rust
  1.98.

### Dépendances — durcissement supply-chain

- `crossbeam-epoch` 0.9.18 → 0.9.20 : corrige RUSTSEC-2026-0204 (déréférencement
  de pointeur invalide dans `fmt::Pointer`).
- `webbrowser` 1.2.1 → 1.2.4 : corrige RUSTSEC-2026-0257 (injection d'argument
  navigateur sur Unix, chemin `BROWSER`) — pertinent pour le lancement
  navigateur du flux PSC.
- `event-listener` 5.4.1 → 5.4.2 : corrige RUSTSEC-2026-0221 (fuite de tag
  `!Send` via `StackSlot`).
- `chacha20` 0.10.0 → 0.10.2 et `spin` 0.9.8 → 0.9.9 : versions yanked
  remplacées.
- `cargo audit` : 0 vulnérabilité, 0 warning (précédemment 2 vulnérabilités + 3
  warnings allowed). `cargo deny check advisories` : ok.

### Infrastructure — Edition 2024 et Rust 1.96

- Migration des crates du workspace vers `edition = "2024"`.
- `rust-version` aligné à `1.96` sur `heelonvault-core`, `heelonvault-app` et
  `sqlx-shim`.
- Ajout de `rust-toolchain.toml` (`1.96.0`) pour un environnement de build/lint
  homogène local + CI.
- Durcissement de compatibilité Rust 2024: corrections des usages
  `std::env::*_var` dans les zones de test premium via configuration explicite
  (sans mutation globale d'environnement).
- Passage clippy 1.96 à zéro warning (`-D warnings`) sur le périmètre
  core/premium.

### Dépendances

- Mise à jour des dépendances `Cargo.lock` vers les versions compatibles Rust
  1.96 les plus récentes.
- Mise à jour de la référence git `heelonvault-premium` consommée par l'app
  core.
- Validation supply-chain conservée: `cargo audit` (exit 0) et
  `cargo deny check advisories` (ok).

### Installation Linux — durcissement migrations

- `scripts/install-core.sh` valide désormais le payload migrations après copie
  (`/opt/heelonvault/migrations`) : parité des noms `.sql` et du contenu fichier
  par fichier.
- Le `run.sh` généré exporte explicitement
  `HEELONVAULT_MIGRATIONS_DIR=/opt/heelonvault/migrations` pour forcer un chemin
  stable en production.
- L'installation échoue en mode bloquant si le dossier migrations est absent ou
  vide.

### 🔒 Sprint 2: Sécurité et Dette Technique

#### Protection contre le Brute-Force par IP

- **Rate Limiting IP-based** : Nouvelle table `login_attempts_ip` pour tracer
  les tentatives de connexion par adresse IP, indépendamment du username.
- **Politique configurable** : `IpRateLimitPolicy` avec `max_attempts` (20 par
  défaut), `lock_duration_secs` (3600s), et `window_duration_secs` (3600s).
- **Service combiné** : `CombinedRateLimitService` intègre le rate limiting par
  username (existante) et par IP (nouvelle) pour bloquer les attaques
  systématiques.
- **Purge automatique** : `cleanup_expired()` supprime les entrées de lock
  expirées.
- **Migration** : `0016_ip_rate_limiting.sql` crée la table et l'index.

#### Sécurité Supply-Chain

- **cargo-deny** : Intégration de l'outil d'audit des dépendances pour prévenir
  les vulnérabilités connues et les problèmes de licences.
- **deny.toml** : Configuration avec vérification des advisories de sécurité,
  ban des crates problématiques, et validation des licences.

#### Qualité de Code

- **Tests de sécurité SQL Injection** : Nouvelle batterie de tests dans
  `tests/security_sql_injection.rs` pour valider la résistance aux injections
  SQL.
- **Correction des imports** : Remplacement de `heelonvault_rust` par
  `heelonvault_core` dans toute la base de tests (69 occurrences).

### Infrastructure — Polyrepo Open Core (Phase 5f)

- `heelonvault-core v1.1.0` publié sur
  [crates.io](https://crates.io/crates/heelonvault-core) : la bibliothèque cœur
  est désormais un artefact public réutilisable.
- `heelonvault-premium` extrait dans un dépôt privé séparé
  (`ppaperso/HeelonVault-Premium`) : le code premium n'est plus exposé dans le
  dépôt public.
- `heelonvault-app` référence le premium via dépendance git optionnelle ; le
  build communautaire (`cargo check --workspace`) ne télécharge jamais le dépôt
  privé.
- `Cargo.toml` (workspace root) : patches locaux configurés pour le
  développement conjoint (pas de réseau requis en local).
- VSCode workspace mis à jour en mode multi-root (HeelonVault +
  HeelonVault-Premium).

### Infrastructure — Mise à jour SQLx 0.8 → 0.9 et élimination RSA (Phase 5e)

- Dépendance `sqlx` passée de `0.8` à `0.9` dans `heelonvault-core` et
  `sqlx-shim` (API compatible, aucune modification applicative).
- **Vulnérabilité RUSTSEC-2023-0071 éliminée** : le crate `rsa` (timing
  side-channel sur PKCS#1 v1.5) était une dépendance transitive de sqlx 0.8 ; il
  n'est plus présent dans l'arbre de dépendances.
- `cargo audit` : 0 vulnérabilités actives (431 dépendances analysées).

### Infrastructure — MSRV 1.94 → 1.95

- `rust-version = "1.95"` aligné dans les 4 membres du workspace
  (`heelonvault-core`, `heelonvault-app`, `heelonvault-premium`, `sqlx-shim`).
- Toolchain stable mise à jour à `1.95.0` (rustc 59807616e, 2026-04-14).
- Aucun nouveau lint Clippy à corriger avec 1.95.0.

### UX tableau de bord — cartes et productivité clavier

- Les cartes secrets utilisent un flux souris/clavier plus prévisible :
  - clic simple = sélection,
  - double-clic = ouverture de l'éditeur.
- Suppression des actions d'édition/suppression directement sur la carte pour
  réduire le bruit visuel ; les actions de maintenance passent par les écrans
  dédiés.
- Tri des cartes orienté usage (`usage_count` décroissant) pour prioriser les
  secrets les plus consultés.
- Ajout/clarification des badges cartes : robustesse, incomplet, doublon, usage.
- Raccourcis globaux sur la carte active : `Ctrl+C` (copie secret), `Ctrl+L`
  (copie login), `Ctrl+U` (ouverture URL).

### Secrets de santé — marquage manuel et détection locale

- Nouveau marqueur persistant « Accès données de santé » dans le formulaire de
  création/édition.
- Détection locale automatique à haute confiance pour qualifier certains secrets
  santé sans configuration utilisateur.
- Nouveau filtre rapide `#sante` dans la recherche pour cibler les secrets
  marqués/détectés santé.
- Badge « Sante » ajouté sur les cartes concernées pour un repérage immédiat.

### Badge d'état PIN et minuteur de session

- Ajout d'un badge cliquable **« PIN actif »** dans la barre de titre,
  synchronisé en temps réel avec l'état du cache PIN.
- Trois états visuels progressifs selon le temps restant :
  - **Nominal** (> 2 h) : badge blanc semi-transparent standard.
  - **Avertissement** (≤ 2 h, > 15 min) : bordure et texte ambre — indication
    visuelle de renouvellement conseillé.
  - **Critique** (≤ 15 min) : fond ambre rempli, texte « PIN · Xm », animation
    `pulse` 2 s.
- Infobulle permanente sur le badge : _« Session sécurisée par PIN — Expire dans
  Xh Ym »_.
- Timer GLib 60 s géré par fermeture interne (`glib::timeout_add_local`) :
  annulation propre via `SourceId::remove()` à chaque chemin de sortie
  (déconnexion, épuisement des tentatives, quitter).
- Cycle de vie étanche : badge et timer se réinitialisent immédiatement sur tout
  chemin de sortie ; le double-remove est prévenu par mise à `None` du
  `SourceId` avant le retour `Break`.
- Méthode `PinCache::remaining(hard_timeout) -> Duration` ajoutée (retourne
  `ZERO` si déjà expiré).
- Correction : couleur du texte badge illisible sur le fond sombre de la barre
  de titre (règles CSS `headerbar button.header-pin-badge label`).
- Correction : badge restait « PIN actif » après expiration automatique du cache
  (synchronisation via `on_pin_state_cb`).
- Correction : bouton « Quitter l'application » manquant sur la fenêtre de
  déverrouillage PIN.
- Localisation FR/EN : nouvelle clé `pin-tooltip-secure`.

### Déverrouillage rapide par code PIN

- Nouveau service `pin_cache_service` : cache en mémoire de la clé maître
  protégée par Argon2id (8 Mio, t=3) + AES-256-GCM, jamais persisté sur disque.
- Dialogue `pin_setup_dialog` : activation et désactivation du PIN depuis le
  profil utilisateur (4 à 8 chiffres).
- Dialogue `pin_unlock_dialog` : saisie du PIN lors du déverrouillage
  automatique de session.
- Intégration auto-lock : un logout provoque un verrouillage PIN (si actif)
  plutôt qu'une déconnexion complète, conservant la session en mémoire.
- Sécurité : 3 tentatives maximum par cache, timeout dur 12 h, liaison `user_id`
  (empêche le rejeu inter-sessions), nonce AES-GCM aléatoire par activation,
  effacement `zeroize` sur `Drop`.
- Localisation FR/EN complète des messages PIN (entrée, erreur, limite, timeout,
  activation/désactivation).

### Durcissement mémoire — cycle de vie de la clé maître (PR mémoire #1)

- `try_pin_unlock` retourne désormais `Zeroizing<Vec<u8>>` : la garantie
  d'effacement est portée par le type.
- Callback `on_unlocked` redesigné en `Option<Zeroizing<Vec<u8>>>` : `Some(clé)`
  en succès, `None` si le cache est épuisé — supprime l'idiome `Vec::new()`
  comme signal sémantique.
- Suppression du `key.to_vec()` dans `try_pin_unlock` qui retirait
  silencieusement la garantie de zeroize.

### Rotation master key (hardening)

- Service `user_service`: flux durci `rotate_master_key_hardened` active avec
  validation pre/post rotation.
- Rewrap des enveloppes de cles de coffres owner/shared applique via mutation
  atomique SQL.
- Validation de secrets echantillons branchee dans le mode
  `VaultAndSampleSecret`.
- Verification manuelle confirmee: changement de master key effectif en
  execution applicative.
- Verification automatique confirmee: passage large `cargo test` vert.

### UX import CSV (premium)

- `profile_view`: refonte du flux d'import CSV avec 3 etapes utilisateur:
  - previsualisation du fichier (secrets detectes/importables/a revoir),
  - progression visible pendant l'import,
  - bilan final detaille avec les lignes a reprise manuelle.
- `import_service`: import tolerant aux erreurs ligne par ligne avec rapport de
  synthese (`imported`, `failed`, details par ligne) au lieu d'un echec global
  opaque.
- `ui/dialogs/import_progress_dialog`: nouveau dialogue dedie a la progression
  d'import.
- Localisation FR/EN complete des nouveaux messages d'import (preview,
  progression, resume, erreurs).

### Migration legacy v0.4 -> v1.1

- Ajout du script `scripts/export-legacy-v0.4-to-csv.py` pour exporter les bases
  legacy vers un CSV compatible import v1.1.
- Support des layouts legacy par `--profile`, `--workspace-uuid` ou
  `--db-path` + `--salt-path`.

### Dette technique v1.1.0 (issues #5, #6, #7, #8, #9)

- `main`: déplacement de `env::set_var("GSK_RENDERER", "gl")` avant
  l'initialisation du runtime Tokio.
- `import_service`: suppression du bypass global `clippy::disallowed_methods` et
  durcissement du parsing CSV (champs requis explicites, erreurs de validation
  métier).
- `main`: décomposition en sous-unités (flags de démarrage, orchestration
  runtime/UI, builders de services) pour réduire la complexité et la
  duplication.
- `team_service`: décomposition de `share_vault_with_team` et `rotate_vault_key`
  en helpers internes pour isoler résolution de clés membres, persistance des
  partages, et audit.

### Documentation API (issue #10)

- Ajout/complément de documentation `///` sur les traits de services publics
  (`vault_service`, `secret_service`) afin de clarifier les préconditions,
  erreurs et contrats de sécurité.

### Validation

- Validation automatique exécutée après refactor: `cargo test --workspace` et
  `cargo clippy --workspace --all-targets -- -D warnings`.

### UX recherche — barre multi-coffre et popover d'aide premium

- `shell.rs`: ajout du bouton toggle **MultiCoffre** à gauche de la barre de
  recherche ; remplace l'ancienne détection automatique de mode.
- Correction : suppression de `selectable(true)` sur le label du popover d'aide
  — empêchait le retour du focus à la fenêtre principale après un clic droit
  (gel apparent de l'interface).
- Correction : `parse_search_terms` — la syntaxe `champ: valeur` (espace après
  le deux-points) est désormais identique à `champ:valeur`.
- Redesign du popover d'aide (`?`) : structure en trois sections
  (`caption-heading` + `dim-label` + `monospace`), icône
  `help-browser-symbolic`, largeur fixe 348 px, `autohide(true)`.
- Refactorisation : `ContentShell` struct avec closure `refresh_i18n`
  centralisée ; `new_body.inc` délègue tous les mises à jour i18n de la barre en
  un seul appel.
- Clés i18n FR/EN structurées : `main-search-help-no-prefix-title`,
  `main-search-help-no-prefix-body`, `main-search-help-prefix-title`,
  `main-search-help-fields`, `main-search-help-examples`,
  `main-search-help-fuzzy`.

### Sécurité dépendances (issue #13)

- Mise à jour transitive de la chaîne TLS dans `Cargo.lock`: `rustls-webpki`
  `0.103.10` -> `0.103.13`, `rustls` `0.23.37` -> `0.23.40`.
- Vérification lockfile: la version vulnérable `rustls-webpki 0.103.10` n'est
  plus présente.
- Validation post-correction exécutée: `cargo check`,
  `cargo test --locked --all-targets --no-run`,
  `cargo clippy --all-targets --all-features -- -D warnings`.
- Impact sécurité attendu: correction de l'alerte Dependabot high et des 2
  alertes low associées à `rustls-webpki`, après push sur `main`.

## [1.1.0] — 2026-05-13

### Sécurité authentification et 2FA

- Durcissement du changement de mot de passe: comparaison de l'ancien et du
  nouveau mot de passe en mode constant-time dans `auth_service`.
- Durcissement du flux login: un mot de passe invalide incrémente désormais
  correctement `auth_policy.failed_attempts` (les tentatives ne sont plus
  perdues dans ce chemin).
- Ajout d'un garde anti-rejeu TOTP côté service: un code TOTP déjà validé ne
  peut pas être réutilisé immédiatement dans la même fenêtre temporelle.

### Anti brute-force et UX de verrouillage

- Ajout d'un backoff progressif sur les tentatives échouées dans
  `auth_policy_service` (croissance exponentielle bornée), en complément de la
  fenêtre de verrouillage existante.

### Durcissement import CSV

- Ajout de limites de sécurité sur l'import CSV: taille maximale de fichier,
  nombre maximal de lignes et longueur maximale par champ.
- Validation stricte des URL importées: seuls les schémas `http://` et
  `https://` sont acceptés.

### Permissions fichiers sensibles

- Export backup `.bak` et `.hvb`: permissions fichiers durcies en mode
  propriétaire (`0600` sur Unix).
- Restauration backup: base SQLite restaurée avec permissions durcies (`0600`
  sur Unix).

### Tests

- Nouveaux tests unitaires ajoutés pour:
  - rejet d'un changement de mot de passe identique,
  - validation URL import CSV,
  - calcul du backoff auth policy.
- Validation complète exécutée: `cargo test` vert après changements.

## [1.0.4] — 2026-04-14

### Sécurité dépendances

- Correction de l'alerte `rand` (issue Dependabot): retrait du chemin vulnérable
  `rand 0.8.5` du graphe résolu, pin sur `rand 0.9.3`.
- Génération de clé de récupération BIP39 migrée vers entropie `getrandom`
  explicite, sans feature `bip39/rand`.
- Sortie de l'agrégateur `sqlx` vers un shim SQLite-only (`crates/sqlx-shim`)
  pour supprimer les dépendances inutiles (`sqlx-mysql`, `sqlx-postgres`) du
  lockfile/SBOM.

### SBOM, attestation et release

- Industrialisation SBOM CycloneDX 1.4: script local `scripts/generate-sbom.sh`,
  contrôle CI d'obsolescence (`check-sbom`) et publication release
  (`generate-sbom-artifact`).
- Publication des artefacts SBOM `sbom.cyclonedx.json` +
  `sbom.cyclonedx.json.sha256` avec attestation de provenance GitHub
  (`actions/attest-build-provenance@v4`).
- Homogénéisation des jobs release Linux/Windows/macOS avec checksums et upload
  via `gh release`.

### CI/CD et robustesse macOS

- Correction du packaging macOS `.app/.dmg` (staging GDK-Pixbuf, symlinks
  Homebrew résolus, checksum DMG via `shasum -a 256`).
- Ajout explicite de `gdk-pixbuf` dans les dépendances Homebrew des workflows
  macOS.
- Suppression des warnings Node 20 résiduels en retirant le cache Homebrew
  `actions/cache@v4` des jobs macOS.

### Documentation et conformité

- Mise à jour de `README.md` / `README.en.md` en 1.0.4 et ajout de la section
  SBOM signé.
- Alignement de `THIRD_PARTY_LICENSES.md` et `sbom.cyclonedx.json` avec le
  graphe dépendances final.

## [1.0.3] — 2026-04-10

### Refactoring UI

- Finalisation du découpage des écrans Rust volumineux en modules dédiés pour
  `login_dialog`, `main_window`, `profile_view` et les flux associés.
- Respect de la contrainte de maintenabilité: aucun fichier UI Rust actif
  au-dessus de 800 lignes.
- Extraction des helpers de sizing et de sous-composants UI pour réduire le
  couplage local et clarifier les responsabilités.

### Nettoyage technique

- Suppression des fichiers de split intermédiaires non référencés laissés
  pendant le refactoring.
- Vérification que les images `assets/images/user-guide` restent uniquement
  consommées par la documentation, sans embarquement runtime involontaire.

### Validation

- Validation de la version sur `cargo check`, `cargo clippy`, `cargo test` et
  `cargo fmt --all -- --check`.

### Version

- Passage de la version applicative et documentaire à **1.0.3**.

## [1.0.1] — 2026-04-06

### Documentation produit

- Ajout d'un **guide utilisateur bilingue** (`docs/USER_GUIDE.md` et
  `docs/USER_GUIDE.en.md`) avec ton orienté manuel utilisateur final.
- Intégration des captures d'écran réelles de l'interface dans les sections
  écran par écran (initialisation, login, dashboard, création de secrets,
  profil/sécurité, import/export, administration utilisateurs/équipes,
  corbeille).
- Structuration du guide avec table des matières et numérotation formelle des
  écrans/captures.

### CI/CD et packaging Linux

- Smoke test mutualisé (`scripts/smoke-test.sh`) avec mode `--install/--remove`,
  validation des permissions et des entrées desktop.
- Renforcement des workflows CI/Release : cache Rust, job Fedora en conteneur,
  checksum externe `.sha256`, attestation de provenance, inclusion des scripts
  core dans `dist/`.

### Version

- Bump de la version applicative et documentaire vers **1.0.1**.

## [1.0.0] — 2026-04-02

### Release stable

- Passage officiel en **1.0.0** (sortie stable), suppression du suffixe beta
  dans la version applicative et la documentation de référence.

### Rapport d'audit PDF

- En-tête premium visuel simplifié: suppression de l'encadré or.
- Nouveau titre principal en noir: **REGISTRE DE TRAÇABILITÉ DES ACCÈS**.
- Journal d'audit exporté sous forme de tableau exploitable (date, action,
  acteur, cible, détail).

### Traçabilité et lisibilité

- Résolution des identités acteur par nom d'affichage / nom utilisateur dans les
  exports.
- Enrichissement des cibles d'audit avec noms de coffre et titres de secrets
  quand disponibles.
- Enrichissement de l'événement `secret.created` avec le titre du secret dans le
  détail d'audit.

## [0.9.4-beta] — 2026-04-01

### Licence

- Passage de la licence Source-Available propriétaire à **Apache 2.0** :
  utilisation, modification et redistribution libres ; copyright et marque
  HEELONYS conservés.

### Système de licence applicative (LicenseService)

- Vérification Ed25519 des licences signées (fichier
  `~/.config/heelonvault/license.hvl` en dev, `/etc/heelonvault/license.hvl` en
  prod).
- Format JSON avec champ `payload` (objet JSON ou chaîne sérialisée) et
  `signature` (hex 128 car. ou base64).
- Fallback automatique sur licence **Community** si aucun fichier n'est présent
  ou si la vérification échoue.
- Tolérance automatique des espaces et du préfixe `0x` dans les valeurs
  hexadécimales (`sanitize_hex_input`).
- Journalisation audit `LicenseCheckSuccess` / `LicenseCheckFailure` au
  démarrage de l'application.

### Badges de licence en interface

- Badge **"Licence free"** / **"Licence pro — CLIENT"** sur la page de login
  (section hero), visible avant toute authentification.
- Badge de licence dans le bandeau d'en-tête de la fenêtre principale (à côté du
  badge BETA).
- Style CSS haute-visibilité `.login-license-badge` (dégradé vert sarcelle).
- Clés i18n `license-status-community`, `license-status-professional`,
  `license-status-invalid` ajoutées en FR/EN.

---

## [0.9.3-beta] — 2026-03-31

### Tableau de bord de sécurité

- Fenêtre de tableau de bord sécurité rendue via WebKitGTK (WebView-first, sans
  fallback GTK).
- Score de coffre global calculé en temps réel avec évaluation `zxcvbn`.
- Traductions dédiées en FR et EN pour tous les labels du tableau de bord.

### Historique de connexion

- Enregistrement de chaque connexion réussie dans la table `login_history`
  (migration 0007).
- Affichage de l'historique dans la vue `Profil & Sécurité`.

### Activation TOTP 2FA

- Activation guidée via QR-code dans `Profil & Sécurité`.
- Vérification obligatoire du premier code avant activation définitive.
- Secret TOTP chiffré en base (migration 0009).

### Corrections et robustesse

- Restauration de secret depuis la corbeille : transaction atomique avec
  restauration automatique du coffre parent si nécessaire (évite l'état "secret
  invisible").
- Résolution du coffre dans le dialogue d'édition des secrets multi-coffres.
- Correction de la persistance de l'enveloppe de mot de passe au rechargement.

---

## [0.9.2-beta] — 2026-03-27

### Internationalisation et UX

- Sélecteur de langue de login remplacé par des drapeaux FR/EN.
- Correction d'un gel UI lors des changements de langue sur l'écran de login.
- Harmonisation du rafraîchissement i18n dans les zones globales de la fenêtre
  principale (sidebar, tooltips, placeholders, titres de vues).
- Persistance et application à chaud de la langue utilisateur dans
  `Profil & Sécurité`.

### Installation, CI/CD et fiabilité release

- Installateur renforcé avec vérification explicite des artefacts critiques
  (`run.sh`, entrées desktop).
- Installation de deux entrées desktop (`com.heelonvault.rust.desktop` et
  `heelonvault.desktop`) pour compatibilité environnementale.
- Smoke test installateur ajouté au workflow de release.
- Pipeline CI dédié (`.github/workflows/ci.yml`) : format, lint, build,
  compilation des tests, validation desktop, smoke test.

### Bootstrap, clé de récupération et sauvegarde sécurisée

- Assistant d'initialisation en 3 étapes dans le dialogue de login : identité →
  serment (phrase 24 mots) → en attente.
- Phrase mnémotechnique 24 mots (style BIP39) générée à l'initialisation via
  `BackupService::generate_recovery_key()`.
- Vérification obligatoire de 2 mots tirés au sort avant validation.
- Copie presse-papier avec effacement automatique après 60 secondes.
- Ré-export de la clé de récupération depuis `Profil & Sécurité` pour tout
  administrateur.
- `BackupApplicationService` : contrôle d'accès RBAC sur les exports/imports
  `.hvb`.
- Journal d'audit introduit (table `audit_log`, migration 0013).

### Partage équipe, RBAC et UX admin

- Correction du partage de coffre vers une équipe : dérivation de la clé membre
  depuis `password_envelope` si la clé explicite n'est pas fournie.
- Protection anti faux-positif : échec explicite si aucun membre n'a reçu de clé
  de coffre.
- Sélecteur explicite de coffre dans le dialogue de partage (plus d'ambiguïté
  sur la cible).
- Badge ADMIN dans l'en-tête à côté de l'identité connectée.
- Affichage de l'état "coffre partagé" pour les coffres propriétaires.
- Normalisation des labels de badges FR en majuscules.
- Nettoyage i18n : suppression de la clé obsolète `main-vault-shared-badge`.

### Documentation bilingue

- Couverture FR/EN sur l'ensemble des documents Markdown opérationnels.
- Index central de documentation bilingue dans `docs/README.md`.

---

## [0.9.1-beta] — 2026-03-01

### Architecture initiale Rust

- Migration complète de l'architecture Python vers Rust (GTK4 + libadwaita).
- Couche service/repository/model en Rust avec `sqlx` et 9 migrations initiales.
- Authentification Argon2id, chiffrement AES-256-GCM, TOTP RFC 6238.
- Multi-utilisateur avec coffres isolés par utilisateur.
- Recherche multi-champs avec normalisation Unicode.
- Logs structurés JSON rotatifs via `tracing`.
- Politique Clippy sécurité (`clippy.toml`) interdisant `unwrap()`/`expect()`
  sur les chemins sensibles.
