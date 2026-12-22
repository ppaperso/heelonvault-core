login-button = Déverrouiller le coffre
login-button-verify = Vérifier
login-window-title = Connexion
login-hero-title = Déverrouillez votre coffre
login-hero-subtitle = Chiffrement local · Contrôles des liens en ligne sur consentement
login-banner-suffix = · Coffre
login-banner-tagline = Vos secrets restent chez vous.
login-banner-note = Déverrouillage par clé de coffre enveloppée sous mot de passe maître ou phrase de récupération.
login-username-label = Identifiant
login-username-hint = Nom d'utilisateur, nom affiché ou adresse e-mail
login-password-label = Mot de passe
login-restore-button = Récupérer ma base
login-totp-back = Retour aux identifiants
login-totp-title = Vérification en deux étapes
login-totp-subtitle = Saisissez le code à 6 chiffres de votre application d'authentification.
login-back-button = Quitter
security-center-title = Centre de sécurité
security-center-new = Nouveau
security-center-subtitle = Comprenez les risques. Protégez l'essentiel.
security-center-refresh = Analyser mes coffres
security-center-cancel = Annuler
security-center-more = Afficher 50 éléments supplémentaires
security-center-ready = Diagnostic de sécurité pas encore disponible
security-center-updating = Actualisation de votre diagnostic de sécurité en arrière-plan…
security-center-scope = Analysez les coffres accessibles. Aucun appel réseau.
security-center-local = Analyse locale en cours. Vous pouvez l'annuler à tout moment.
security-center-progress = { $count } éléments analysés…
security-center-summary = { $count } éléments méritent votre attention
security-center-coverage = { $count } éléments · { $vaults } coffres · { $unavailable } coffres indisponibles · { $unreadable } mots de passe illisibles · { $time }
security-center-composition = Mots de passe : { $passwords } · phrases de passe : { $passphrases }
security-center-kinds = Type de mot de passe
security-center-kinds-all = Tous les types
security-center-partial = Analyse incomplète. Les données indisponibles ne sont pas considérées comme saines.
security-center-error = Analyse indisponible
security-center-error-detail = Impossible de charger vos coffres. Réessayez ; aucun résultat sain ne peut en être déduit.
security-center-no-findings = Aucun constat dans cette sélection. Cela ne garantit pas l'absence de compromission.
security-center-privacy = Diagnostics locaux uniquement. Les contrôles DNS/TLS en ligne sont disponibles dans l'éditeur, sur consentement pour chaque contrôle. La réputation des liens n'est pas vérifiée.
security-center-vaults = Tous les coffres accessibles
security-center-edit = Ouvrir l'élément
security-center-access-error = Impossible d'ouvrir cet élément. Votre session ou vos droits ont peut-être changé.
security-center-correction-help = Modifiez les identifiants sur le service externe avant de mettre à jour le coffre. Modifier le coffre seul ne change pas le compte distant.
security-card-all = Éléments à examiner
security-card-reused = Mots de passe réutilisés
security-card-weak = Mots de passe faibles
security-card-expiry = Expiration
security-card-urls = Liens à examiner
security-kind-weak = Faible
security-password-unavailable = Robustesse inconnue
security-kind-reused = Réutilisé
security-kind-expired = Expiré
security-kind-expiring = Expire bientôt
security-kind-url = Lien à vérifier
security-kind-unavailable = Données à vérifier
security-reuse-group = Mot de passe commun — vérifiez chaque compte
security-finding-weak = Mot de passe faible : l'estimateur partagé lui attribue moins de 3 sur 4.
security-finding-reused = Ce mot de passe est réutilisé par un autre élément accessible. Utilisez un mot de passe unique par compte.
security-finding-weak-passphrase = Phrase de passe faible : l'estimateur partagé lui attribue moins de 3 sur 4. Allongez-la avec des mots tirés au hasard plutôt qu'avec des mots courants ou une phrase connue.
security-finding-reused-passphrase = Cette phrase de passe est réutilisée par un autre élément accessible. Utilisez une phrase de passe unique par compte.
security-finding-expired = Ce secret a atteint sa date d'expiration configurée.
security-finding-expiring = Ce secret expire dans les 30 jours.
security-finding-invalid-expiry = La date d'expiration est illisible. Vérifiez-la dans l'éditeur.
security-finding-unreadable = Ce mot de passe n'a pas pu être analysé. Il n'est pas considéré comme sain.
security-finding-metadata = Certaines métadonnées sont illisibles. Vérifiez l'élément.
security-url-empty = Aucune URL — aucun contrôle de lien
security-url-invalid = URL invalide — saisissez une adresse complète avec https://
security-url-scheme = Protocole non pris en charge — seuls HTTP et HTTPS sont évalués
security-url-credentials = Identifiants intégrés — retirez le nom d'utilisateur et le mot de passe de l'URL
security-url-http = HTTP — cette adresse ne demande pas de connexion chiffrée
security-url-local = Hôte interne ou adresse IP — contrôles automatiques en ligne désactivés
security-url-international = Domaine internationalisé — vérifiez son écriture technique avant connexion
security-url-unverified = HTTPS demandé — certificat et réputation non vérifiés
security-url-check = Vérifier DNS / TLS…
security-url-network-off = Non vérifié en ligne. L'enregistrement reste possible hors ligne.
security-url-reputation-off = Réputation : non vérifiée. HTTPS ne prouve pas la fiabilité d'un site.
security-url-consent-title = Se connecter à ce domaine ?
security-url-consent-body = Cible : { $origin }. Le résolveur DNS et le site peuvent observer le domaine et votre adresse IP. Seul l'hôte est contacté : aucune page, chemin, requête, secret, cookie ou identifiant n'est transmis. La validation TLS utilise les racines de confiance ; les adresses internes sont bloquées. La réputation et l'existence de la page ne sont pas vérifiées. Autoriser uniquement ce contrôle ?
security-url-checking = Vérification DNS et TLS… (8 secondes maximum)
security-url-result = { $result } · Vérifié à { $time }
security-url-tls-ok = Certificat TLS valide pour cet hôte lors du contrôle — sans garantie de fiabilité du site
security-url-tls-error = Échec TLS — le certificat ou la négociation n'a pas pu être validé
security-url-blocked = Destination interne ou réservée — aucune connexion autorisée
security-url-timeout = Délai dépassé — état inconnu
security-url-dns-error = DNS indisponible — état inconnu
security-url-connection-error = Service injoignable — état inconnu
security-url-check-error = Contrôle indisponible — aucune conclusion sur la fiabilité du site
url-badge-https = HTTPS
url-badge-http = HTTP non chiffré
url-badge-invalid = URL invalide
url-badge-scheme = Protocole non pris en charge
url-badge-credentials = Identifiants dans l'URL
url-badge-local = Hôte interne
url-badge-international = Domaine internationalisé
url-badge-unchecked = Non vérifiée
url-badge-checking = Vérification…
url-badge-tls-ok = TLS valide
url-badge-tls-error = Échec TLS
url-badge-blocked = Destination bloquée
url-badge-unknown = État inconnu
url-check-short = Vérifier
url-details = Détails du contrôle de l'URL
login-language-label = Langue
login-language-fr = Français
login-language-en = English
login-greeting-empty = Connexion sécurisée
login-greeting-hello = Bonjour, { $username }
login-account-created = Compte créé, connectez-vous.
login-error-username-required = Saisissez votre identifiant (username, nom affiché ou email) pour continuer.
login-error-password-required = Saisissez votre mot de passe avant de vous connecter.
login-error-invalid-credentials = Identifiants invalides. Merci de patienter avant une nouvelle tentative.
login-error-internal = Une erreur interne est survenue. Merci de réessayer.
login-error-unavailable = Connexion indisponible pour le moment. Merci de patienter.
login-error-interrupted = La tentative de connexion a été interrompue. Merci de patienter.
login-error-retry-now = Vous pouvez réessayer maintenant.
login-error-account-locked = Compte temporairement verrouillé. Nouvelle tentative dans { $seconds }s.
login-password-strength-very-strong = Robustesse : très forte
login-password-strength-strong = Robustesse : forte
login-password-strength-medium = Robustesse : moyenne
login-password-strength-weak = Robustesse : faible
login-restore-dialog-title = Récupération de la base
login-restore-description = Restaurez un export chiffré (.hvb) ou une sauvegarde automatique (.hvba) avec votre phrase de récupération.
login-restore-file-label = Fichier de sauvegarde
login-restore-browse = Parcourir
login-restore-phrase-label = Phrase de récupération (24 mots)
login-restore-password-label = Nouveau mot de passe principal
login-restore-confirm-label = Confirmer le mot de passe
login-restore-cancel = Annuler
login-restore-submit = Restaurer et redémarrer
login-restore-choose-title = Choisir une sauvegarde
login-restore-choose-accept = Sélectionner
login-restore-file-filter = Sauvegardes HeelonVault (*.hvb, *.hvba)
login-restore-error-file-required = Sélectionnez une sauvegarde à restaurer.
login-restore-error-file-missing = La sauvegarde sélectionnée est introuvable.
login-restore-error-phrase-length = La phrase de récupération doit contenir exactement { $count } mots.
login-restore-error-confirm-mismatch = La confirmation du nouveau mot de passe ne correspond pas.
login-restore-error-weak-password = Choisissez un mot de passe principal au moins solide avant de restaurer.
login-restore-error-interrupted = La restauration a été interrompue avant son terme.
login-restore-error-invalid-phrase = Cette phrase de récupération n'est pas valide : vérifiez chaque mot.
login-restore-error-wrong-phrase = Cette phrase ne déchiffre pas ce fichier : phrase incorrecte ou fichier altéré.
login-restore-error-not-a-backup = Ce fichier n'est pas une sauvegarde HeelonVault.
login-restore-error-unsupported-version = Cette sauvegarde utilise un format que cette version ne sait pas lire.
login-restore-error-no-account = Cette sauvegarde ne contient aucun compte.
login-restore-error-multiple-accounts = Cette sauvegarde contient plusieurs comptes : la réinitialisation du mot de passe n'est possible que pour un coffre à compte unique.
login-restore-error-inconsistent = Un coffre de cette sauvegarde ne s'ouvre pas avec la clé du compte. Rien n'a été modifié.
login-restore-error-generic = La restauration a échoué : { $details }
login-restore-success-title = Restauration terminée
login-restore-success-body = La base a été restaurée avec votre nouveau mot de passe. L'application va redémarrer.
login-restore-warning-totp = La double authentification a été désactivée : réactivez-la depuis votre profil.
login-restore-warning-unreadable = { $count } secret(s) de la sauvegarde ne se déchiffrent pas.
login-restore-warning-vaults-without-key = { $count } coffre(s) sans clé ont été ignores.
profile-status-password-updated-pin-reset = Master key mise à jour. Le code PIN a été désactivé : définissez-en un nouveau.
login-restore-error-recovery-key-missing = Cette sauvegarde ne contient pas de clé de récupération pour ce compte : elle ne peut pas être rouverte avec la phrase.
recovery-key-missing-title = Phrase de récupération à rattacher
recovery-key-missing-body = Votre coffre est désormais protégé par une clé de compte, mais votre phrase de récupération n'a pas pu y être rattachée. Faites un export de la base depuis votre profil : la phrase vous sera redemandée et la récupération sera réactivée.

init-hero-title = Initialisation du coffre-fort
init-hero-subtitle = Première configuration · Créez votre compte administrateur
init-step-label-identity = Étape 1 sur 2
init-step-label-oath = Étape 2 sur 2
init-username-label = Identifiant administrateur
init-password-label = Mot de passe principal
init-password-hint = 12 caractères et 4 catégories, ou 14 caractères et 3 catégories
init-confirm-label = Confirmer le mot de passe
init-next-button = Continuer →
init-oath-warning = Notez ces 24 mots et conservez-les en lieu sûr. Ils sont nécessaires pour restaurer votre coffre-fort. HeelonVault ne peut pas les récupérer pour vous.
init-recovery-key-title = Clé de secours (24 mots)
init-copy-button = Copier la clé (efface dans 60s)
init-verify-hint = Pour confirmer, saisissez le mot n°{ $a } et le mot n°{ $b } ci-dessous.
init-verify-label-a = Mot n°{ $index }
init-verify-label-b = Mot n°{ $index }
init-verify-placeholder = Saisissez le mot...
init-confirm-button = Initialiser mon coffre-fort
init-progress-label = Création du compte en cours...
init-error-username-empty = Saisissez un nom d'utilisateur pour continuer.
init-error-passwords-mismatch = Les deux mots de passe ne correspondent pas.
init-error-strength = Le mot de passe est trop faible (score minimum : Solide).
init-error-word-wrong = Le mot saisi ne correspond pas. Vérifiez votre clé de secours.
init-error-already-initialized = Le coffre-fort est déjà initialise. Utilisez le formulaire de connexion.

auth-error = Erreur d'authentification
    .title = Accès refusé
    .description = Le mot de passe ou le code TOTP est incorrect. Veuillez réessayer.

twofa-badge-disabled = Désactivée
twofa-badge-enabled = Activée

profile-totp-code-empty-error = Code TOTP requis pour confirmer l'activation.
profile-totp-code-format-error = Le code TOTP doit contenir exactement 6 chiffres.
profile-totp-code-invalid-error = Code TOTP invalide. Vérifiez votre application d'authentification.

login-totp-code-missing-error = Code TOTP requis. Saisissez le code TOTP à 6 chiffres de votre application.
login-totp-code-invalid-error = Code TOTP invalide. Vérifiez votre application d'authentification.

toast-secret-saved = Secret "{ $name }" enregistré avec succès.
toast-secret-deleted = "{ $name }" a été déplacé vers la corbeille.
toast-password-copied = Mot de passe copié (effacement dans { $seconds } s).
toast-totp-copied = Code TOTP copié (valable { $valid } s, effacement dans { $seconds } s).
toast-login-copied = Login copié (effacement dans { $seconds } s).
toast-url-opened = Ouverture du navigateur…
toast-url-opened-login-copied = Navigateur ouvert, login copié (effacement dans { $seconds } s).

add-edit-window-title-create = Nouveau secret
add-edit-window-title-edit = Modifier le secret
add-edit-header-title-create = Ajouter un secret
add-edit-header-title-edit = Modifier le secret
add-edit-header-subtitle-create = Sélectionnez un type puis renseignez les champs associés.
add-edit-header-subtitle-edit = Mettez à jour les champs souhaités. Laissez le secret vide pour le conserver.

add-edit-field-category-label = Catégorie
add-edit-field-title-label = Titre *
add-edit-field-title-placeholder = Nom lisible du secret
add-edit-field-tags-short = Tags
add-edit-category-input-placeholder = Choisir ou créer…
add-edit-tags-input-placeholder = Ajouter un tag…
add-edit-tags-count = { $count }/{ $max }
add-edit-tags-limit = 5 tags maximum — retirez-en un pour en ajouter un autre
add-edit-chip-remove = Retirer « { $value } »
add-edit-classification-help-tooltip = À quoi servent la catégorie et les tags ?
add-edit-classification-help-category = Catégorie : le classement principal du secret, une seule par secret (par exemple « Travail » ou « Personnel »). Tapez pour choisir une catégorie déjà utilisée ou en créer une, puis Entrée.
add-edit-classification-help-tags = Tags : jusqu'à 5 mots-clés libres pour affiner (par exemple « prod », « client-a »). Entrée, Tab ou une virgule transforment le texte en badge ; Retour arrière retire le dernier.
add-edit-classification-help-search = Les deux servent à retrouver vos secrets dans la recherche : category:travail ou tag:prod. Ils sont indépendants du type de secret (mot de passe, token API…).
add-edit-field-type-label = Type de secret
add-edit-type-pill-password = Mot de passe
add-edit-type-pill-api-token = Token API
add-edit-type-pill-ssh-key = Clé SSH
add-edit-type-pill-document = Document
add-edit-type-section-password = Champs Mot de passe
add-edit-type-section-api-token = Champs Token API
add-edit-type-section-ssh-key = Champs Clé SSH
add-edit-type-section-document = Champs Document
add-edit-field-login-label = Nom d'utilisateur / Login
add-edit-field-login-placeholder = alice@example.com
add-edit-field-url-label = URL
add-edit-field-url-placeholder = https://example.com
add-edit-field-notes-label = Notes
add-edit-field-validity-label = Validité
add-edit-field-validity-unlimited = Validité illimitée
add-edit-current-vault-label = Coffre actuel : { $name }
add-edit-target-vault-label = Coffre cible : { $name }
add-edit-target-vault-current = Coffre cible : { $name } (actuel)
add-edit-change-vault-button = Changer de coffre
add-edit-change-vault-title = Changer le coffre cible
add-edit-vaults-label = Coffres
add-edit-vault-badge-current = Actuel
add-edit-vault-badge-target = Cible
add-edit-vaults-empty = Aucun autre coffre

editor-unsaved = Modifications non enregistrées
editor-discard-title = Abandonner les modifications ?
editor-discard-body = Les modifications de ce secret ne sont pas enregistrées. Le verrouillage de sécurité reste prioritaire et abandonne le brouillon.
editor-keep-editing = Continuer la modification
editor-discard = Abandonner les modifications
main-list-retry = Réessayer le chargement
main-vaults-load-failed = Impossible de charger la navigation des coffres. Actualisez pour réessayer.
main-list-pill-loading = Chargement…
main-list-pill-failed = Liste indisponible
main-list-pill-partial = Partiel · { $loaded }/{ $total } coffres
main-list-pill-unreadable = { $items ->
    [one] 1 entrée illisible
   *[other] { $items } entrées illisibles
}
main-list-pill-global = MultiCoffre · { $total } coffres
main-filter-count = { $visible }/{ $loaded }
main-filter-count-tooltip = { $visible } entrées affichées sur { $loaded } chargées
main-filter-chip-search = « { $query } »
main-filter-chip-remove = Retirer ce filtre
main-filter-clear-all = Tout effacer
main-list-complete = Coffre chargé. Les compteurs portent sur les entrées chargées.
main-list-complete-global = Tous les coffres sont chargés ({ $loaded }/{ $total }). Les compteurs portent sur les entrées chargées.
main-list-partial = Résultats partiels : { $loaded }/{ $total } coffres chargés ; { $failed } coffres indisponibles, { $items } entrées illisibles. Les compteurs et contrôles portent uniquement sur les entrées chargées.
main-list-partial-empty-title = Aucune entrée chargée — résultats incomplets
main-list-partial-empty-description = Certaines données n'ont pas pu être lues. Cela ne signifie pas que vos coffres sont vides. Réessayez le chargement.
add-edit-button-cancel = Annuler
add-edit-button-save-create = Enregistrer
add-edit-button-save-edit = Mettre à jour

add-edit-error-title-required = Le titre est obligatoire.
add-edit-error-secret-required = Le secret est obligatoire pour ce type.
add-edit-error-save-failed = Impossible d'enregistrer le secret pour le moment. Réessayez.
add-edit-error-load-failed = Impossible de charger le secret pour édition. Réessayez dans un instant.

add-edit-password-label = Mot de passe *
add-edit-password-placeholder = Saisissez un mot de passe
add-edit-password-generate = Générer
password-kind-password = Mot de passe
password-kind-passphrase = Phrase de passe
password-kind-passphrase-tooltip = Une suite de mots aléatoires : longue, facile à retenir et à taper
generator-regenerate = Régénérer
generator-use = Utiliser cette valeur
generator-preview-pending = Aperçu non appliqué : utilisez cette valeur ou fermez le générateur.
generator-applied-pending = Nouvelle valeur prête à enregistrer.
generator-error-preview-pending = Utilisez la valeur générée ou fermez le générateur avant de mettre à jour.
generator-error-kind-unchanged = Pour changer de type, saisissez ou appliquez une nouvelle valeur.
add-edit-error-password-reused = Cette valeur est actuelle ou figure parmi les 10 précédentes. Choisissez-en une autre.
add-edit-error-move-password = Modifiez le mot de passe et déplacez le secret en deux étapes séparées.
toast-password-updated = Mot de passe mis à jour dans le coffre. Pensez à le modifier aussi sur le site concerné.
generator-entropy = ≈ { $bits } bits · { $level }
generator-level-very-weak = Très faible
generator-level-weak = Faible
generator-level-medium = Moyen (minimum CNIL atteint)
generator-level-strong = Fort (ANSSI)
generator-length = Longueur
generator-length-min-hint = Minimum { $min } caractères pour ces options (80 bits, CNIL)
generator-no-class = Activez au moins une famille de caractères.
generator-class-lower = Minuscules (a-z)
generator-class-upper = Majuscules (A-Z)
generator-class-digits = Chiffres (0-9)
generator-class-symbols = Symboles (!@#…)
generator-exclude-ambiguous = Exclure les caractères ambigus (l, I, O, 0, 1)
generator-words = Nombre de mots
generator-words-min-hint = Minimum { $min } mots pour ces options (80 bits, CNIL)
generator-language = Langue des mots
generator-language-en = Anglais
generator-language-fr = Français (sans accents)
generator-separator = Séparateur
generator-separator-hyphen = Tiret (-)
generator-separator-dot = Point (.)
generator-separator-underscore = Tiret bas (_)
generator-separator-space = Espace
generator-separator-random = Chiffre ou symbole aléatoire
generator-capitalization = Majuscules
generator-capitalization-none = Aucune
generator-capitalization-first = Première lettre
generator-capitalization-random = Aléatoires
generator-extra-digits = Chiffres ajoutés
generator-extra-symbols = Symboles ajoutés
generator-replace-question = Remplacer la valeur actuelle par la valeur générée ?
generator-replace-confirm = Remplacer
generator-replace-cancel = Annuler
add-edit-password-edit-hint = Le champ mot de passe est vide par défaut pour sécurité. Laissez-le vide pour conserver la valeur actuelle. Pour afficher la valeur actuelle avec des étoiles et l'icône œil, activez l'option dédiée dans Profil & Sécurité.

add-edit-api-token-label = Token API *
add-edit-api-token-placeholder = pk_live_... ou token équivalent
add-edit-api-provider-label = Fournisseur
add-edit-api-provider-placeholder = GitHub, Stripe, OpenAI...

add-edit-ssh-private-label = Clé privée SSH *
add-edit-ssh-public-label = Clé publique
add-edit-ssh-public-placeholder = ssh-ed25519 AAAA...
add-edit-ssh-passphrase-label = Passphrase (optionnel)
add-edit-ssh-passphrase-placeholder = Passphrase de protection de clé
add-edit-totp-label = Code TOTP (double authentification, facultatif)
add-edit-totp-placeholder = Lien otpauth:// ou clé secrète du site
add-edit-totp-hint = Collez la clé ou le lien otpauth:// affiché par le site quand vous activez la double authentification (lien « saisir la clé manuellement » sous le QR code).
add-edit-totp-stored = Un code TOTP est enregistré. Laissez le champ vide pour le conserver, ou collez une nouvelle clé pour le remplacer.
add-edit-totp-remove = Supprimer le TOTP
add-edit-totp-error-invalid = Clé TOTP invalide : collez la clé secrète (base32) ou le lien otpauth://totp/ du site.
add-edit-totp-error-too-short = Clé TOTP trop courte : vérifiez qu’elle a été copiée en entier.
add-edit-totp-error-unsupported = Paramètres TOTP non pris en charge (seuls les codes temporels de 6 à 8 chiffres en SHA-1, SHA-256 ou SHA-512 sont acceptés).
add-edit-totp-error-clock = Horloge système invalide : impossible de calculer le code.

add-edit-document-file-label = Fichier *
add-edit-document-file-placeholder = Choisissez un fichier ou collez son chemin
add-edit-document-browse = Parcourir…
add-edit-document-mime-label = Type MIME
add-edit-document-mime-placeholder = application/pdf
add-edit-document-import-hint = Le fichier est chiffré dans le coffre ({ $max } Mo maximum). Les exécutables, scripts, fichiers à macros, raccourcis et images disque sont refusés.
add-edit-document-choose-title = Choisir un document
add-edit-document-choose-accept = Choisir
add-edit-document-choose-cancel = Annuler
add-edit-document-ready = « { $name } » ({ $size }) sera chiffré dans le coffre à l'enregistrement.
add-edit-document-ready-replace = « { $name } » ({ $size }) remplacera le document chiffré à l'enregistrement.
add-edit-document-stored = Document chiffré : { $name } ({ $size }). Choisissez un autre fichier pour le remplacer.
add-edit-document-stored-legacy = Ancien enregistrement : seul le chemin du fichier est conservé. Choisissez le fichier pour le chiffrer dans le coffre.
add-edit-document-export = Exporter…
add-edit-document-export-title = Exporter le document
add-edit-document-export-accept = Exporter
add-edit-document-export-done = Document exporté. Le fichier exporté n'est plus chiffré : supprimez-le après usage.
add-edit-document-export-failed = Impossible d'exporter le document.
add-edit-document-error-empty = Ce fichier est vide.
add-edit-document-error-too-large = Ce fichier dépasse la taille maximale de { $max } Mo.
add-edit-document-error-not-a-file = Ce chemin ne désigne pas un fichier.
add-edit-document-error-invalid-name = Le nom de ce fichier contient des caractères non autorisés.
add-edit-document-error-blocked-type = Ce type de fichier est refusé pour votre sécurité (exécutable, script, macro, raccourci ou image disque).
add-edit-document-error-executable = Ce fichier contient un programme ou un script : il est refusé pour votre sécurité.
add-edit-document-error-unreadable = Impossible de lire ce fichier. Vérifiez le chemin et les droits d'accès.
add-edit-error-document-required = Choisissez le fichier à chiffrer dans le coffre.
document-size-bytes = { $value } o
document-size-kib = { $whole },{ $tenth } Kio
document-size-mib = { $whole },{ $tenth } Mio

common-ok = OK
common-cancel = Annuler

main-connected-label = Connecte: { $name }
main-last-logins-tooltip = Dernières connexions
main-admin-badge = Admin
main-admin-badge-tooltip = Compte administrateur: attention aux opérations sensibles.
main-last-logins-title = Dernières connexions
main-new-secret = Nouveau secret
main-new-secret-tooltip = Créer un secret (Ctrl+N)
main-new-secret-read-only = Ce coffre partagé est en lecture seule pour vous : seul un administrateur du coffre peut y ajouter des secrets.
main-trash-nav = Corbeille
main-audit-title = Audit de sécurité
main-audit-all = Tous
main-audit-weak = Mots de passe faibles
main-audit-duplicates = Doublons
main-categories-title = Types
main-category-all = Tous les types
main-category-passwords = Mots de passe
main-category-passphrases = Phrases de passe
main-category-api-tokens = Tokens API
main-category-ssh-keys = Clés SSH
main-category-documents = Documents sécurisés
main-account-title = Compte
main-profile-security = Profil & Sécurité
main-search-placeholder = Rechercher dans ce coffre
main-search-placeholder-all = Rechercher dans tous les coffres
main-search-keyboard-tooltip = Ctrl+F (Cmd+F sur macOS) : sélectionner la recherche. Entrée : aller au premier résultat. Les flèches déplacent le curseur dans le texte.
main-status-total-tooltip = Nombre total de secrets dans ce coffre
main-status-noncompliant-tooltip = Secrets non conformes: faibles ou en doublon
main-status-incomplete-tooltip = Nombre de secrets incomplets (sans valeur enregistrée, ou login/URL manquants pour les mots de passe)
main-status-never-used-tooltip = Nombre de secrets jamais utilisés (compteur à 0)
main-sort-usage-tooltip = Trier par nombre de copies (les plus copiés en premier)
main-sort-title-tooltip = Trier par nom
main-sort-risk-tooltip = Trier par risque
main-view-grid-tooltip = Affichage en cartes
main-view-list-tooltip = Affichage en liste
main-copy-failed = Impossible de copier le mot de passe.
main-copy-totp-failed = Impossible de copier le code TOTP.
main-reveal-totp-failed = Impossible d’afficher le code TOTP.
main-copy-session-locked = Session verrouillée : reconnectez-vous pour copier.
main-stack-grid = Grille
main-stack-empty = Vide
main-stack-secrets = Secrets
main-stack-editor = Créer/Modifier
main-filtered-empty-title = Aucun secret trouve
main-filtered-empty-description = Ajustez votre recherche ou vos filtres.
main-empty-title = Aucun secret pour le moment
main-empty-description = Ce coffre ne contient encore aucun secret. Créez le premier ci-dessous ou avec Ctrl+N.
main-empty-create = Créer un secret
main-session-locked-title = Session verrouillée
main-session-locked-description = Reconnectez-vous pour réactiver l'accès aux secrets.
main-secrets-loading-title = Chargement des secrets...
main-secrets-loading-description = Veuillez patienter.
main-strength-strong = Robuste
main-strength-weak = Faible

login-history-loading = Chargement...
login-history-empty = Aucune connexion récente
login-history-unavailable = Historique indisponible (chargement échoue).
login-history-date-fr = { $day } { $month } { $year } - { $hour }h{ $minute }
login-history-date-en = { $month } { $day }, { $year } - { $hour }:{ $minute }
month-1 = janvier
month-2 = février
month-3 = mars
month-4 = avril
month-5 = mai
month-6 = juin
month-7 = juillet
month-8 = aout
month-9 = septembre
month-10 = octobre
month-11 = novembre
month-12 = décembre

trash-title = Corbeille
trash-subtitle = Les secrets supprimés de vos coffres restent ici jusqu'à ce que vous les restauriez ou les supprimiez définitivement.
trash-empty-button = Vider la corbeille
trash-count = { $count ->
    [one] 1 secret dans la corbeille
   *[other] { $count } secrets dans la corbeille
}
trash-loading = Chargement de la corbeille…
trash-empty-title = La corbeille est vide
trash-empty-description = Les secrets que vous supprimez arrivent ici. Vous pourrez les restaurer tant qu'ils n'ont pas été supprimés définitivement.
trash-unavailable-title = Corbeille indisponible
trash-unavailable-copy = Impossible de charger la corbeille pour le moment.
trash-retry = Réessayer
trash-secret-fallback-title = Secret sans titre
trash-deleted-at = Supprimé le { $date }
trash-restore-button = Restaurer
trash-restore-tooltip = Remettre ce secret dans son coffre
trash-delete-tooltip = Supprimer définitivement
trash-delete-heading = Supprimer « { $name } » définitivement ?
trash-delete-body = Ce secret sera effacé de façon irréversible et ne pourra plus être restauré.
trash-delete-confirm = Supprimer définitivement
trash-empty-heading = Vider la corbeille ?
trash-empty-body = { $count ->
    [one] Le secret de la corbeille sera effacé de façon irréversible.
   *[other] Les { $count } secrets de la corbeille seront effacés de façon irréversible.
}
trash-empty-confirm = Vider la corbeille
trash-dialog-cancel = Annuler
trash-toast-restored = "{ $name }" a été restauré.
trash-toast-deleted = "{ $name }" a été supprimé définitivement.
trash-toast-emptied = { $count ->
    [one] La corbeille a été vidée (1 secret supprimé).
   *[other] La corbeille a été vidée ({ $count } secrets supprimés).
}
trash-toast-failed = L'opération n'a pas abouti. Réessayez.
toast-trash-open = Voir la corbeille

profile-view-title = Profil & Sécurité
profile-section-info = Compte
profile-section-info-subtitle = Votre identifiant de connexion ne peut pas être modifié.
profile-field-username = Identifiant de connexion
profile-field-display-name = Nom affiché
profile-field-email = Adresse e-mail
profile-field-current-password-email-change = Mot de passe actuel (requis pour changer l'adresse e-mail)
profile-save = Enregistrer
profile-section-password-change = Mot de passe maître
profile-section-password-change-subtitle = Protège l'accès à tous vos coffres
profile-field-current-password = Mot de passe actuel
profile-field-new-password = Nouveau mot de passe
profile-field-confirm-new-password = Confirmer le nouveau mot de passe
profile-rotate-button = Changer le mot de passe
profile-rotate-button-tooltip = Vérifie le mot de passe actuel, puis remplace le mot de passe maître. Vos coffres restent accessibles.
profile-section-security-prefs = Session
profile-auto-lock-title = Verrouillage automatique
profile-auto-lock-1 = Après 1 minute
profile-auto-lock-5 = Après 5 minutes
profile-auto-lock-10 = 10 min
profile-auto-lock-15 = 15 min
profile-auto-lock-30 = Après 30 minutes
profile-auto-lock-never = Jamais
profile-auto-lock-never-warning-title = Désactiver le verrouillage automatique ?
profile-auto-lock-never-warning-body = Choisir "jamais" désactive le verrouillage automatique. Cette configuration est non conforme et augmente fortement le risque de vol ou d'exposition des données si vous quittez votre écran.
profile-show-edit-passwords-title = Afficher le secret actuel dans l'éditeur
profile-show-edit-passwords-hint = Le champ est pré-rempli avec la valeur actuelle à l'ouverture de l'éditeur (mots de passe et leur code TOTP, tokens API, clés privées SSH).
profile-section-2fa-title = Double authentification (TOTP)
profile-2fa-disabled-copy = La 2FA n'est pas activée. Activez-la pour ajouter un code TOTP à la connexion.
profile-2fa-activate = Activer
profile-2fa-setup-copy = Scannez le code QR, puis saisissez un code TOTP à 6 chiffres pour confirmer l'activation.
profile-2fa-secret-base32 = Secret Base32
profile-2fa-code = Code TOTP (6 chiffres)
profile-2fa-confirm = Confirmer
profile-2fa-cancel = Annuler
profile-2fa-enabled-copy = 2FA activée. La connexion demandera un code TOTP après vérification du mot de passe.
profile-2fa-disable = Désactiver
profile-2fa-disable-confirm = Confirmer désactivation
profile-2fa-stack-disabled = Désactivée
profile-2fa-stack-setup = Activation
profile-2fa-stack-enabled = Activée
profile-section-data = Données
profile-export-title = Sauvegarde chiffrée (.hvb)
profile-export-subtitle = Export complet, protégé par votre phrase de récupération
profile-export-button = Exporter…
profile-import-title = Importer depuis un fichier CSV
profile-import-subtitle = Colonnes attendues : name, url, username, password, notes
profile-import-button = Importer…

profile-status-load-failed = Chargement du profil indisponible pour le moment.
profile-status-lock-delay-updating = Mise à jour du délai de verrouillage...
profile-status-lock-delay-warning = Attention: verrouillage automatique désactive (non conforme, risque élevé de fuite de données).
profile-status-lock-delay-updated = Délai de verrouillage automatique mis à jour.
profile-status-lock-delay-failed = Impossible de mettre à jour le délai de verrouillage.
profile-status-show-passwords-updating = Mise à jour de la préférence d'affichage...
profile-status-show-passwords-updated = Préférence d'affichage mot de passe mise à jour.
profile-status-show-passwords-failed = Impossible de mettre à jour cette préférence.
profile-status-saving = Enregistrement des modifications...
profile-status-saved = Profil mis à jour.
profile-status-save-failed = Échec de la mise à jour du profil.
profile-status-password-fields-required = Tous les champs mot de passe sont obligatoires pour mettre à jour la master key.
profile-status-password-confirm-mismatch = La confirmation ne correspond pas au nouveau mot de passe.
profile-status-password-updating = Mise à jour de la master key...
profile-status-password-updated = Master key mise à jour.
profile-status-password-failed = Échec du changement de mot de passe.
profile-status-twofa-profile-missing-start = Profil non charge: impossible de démarrer la configuration 2FA.
profile-status-twofa-ready = Configuration 2FA prête. Scannez le QR puis confirmez avec un code TOTP.
profile-status-twofa-prepare-failed = Impossible de préparer la configuration 2FA.
profile-status-twofa-cancelled = Activation 2FA annulée.
profile-status-twofa-profile-missing-finish = Profil non charge: impossible de finaliser l'activation 2FA.
profile-status-twofa-none-pending = Aucune configuration 2FA en cours.
profile-status-twofa-enabling = Activation 2FA en cours...
profile-status-twofa-enabled = 2FA activée avec succès.
profile-status-twofa-enable-failed = Impossible d'activer la 2FA. Vérifiez vos informations puis réessayez.
profile-status-twofa-interrupted = Opération 2FA interrompue. Réessayez.
profile-status-twofa-verify-failed = Impossible de vérifier le code TOTP. Réessayez.
profile-status-twofa-disabling = Désactivation 2FA en cours...
profile-status-twofa-disabled = 2FA désactivée.
profile-status-twofa-disable-failed = Impossible de désactiver la 2FA.
twofa-error-invalid-clock = Code TOTP invalide. Vérifiez l'horloge de votre appareil puis réessayez.
twofa-error-invalid-setup = Configuration 2FA invalide. Relancez l'activation puis recommencez.
twofa-error-storage = Erreur de stockage locale pendant l'opération 2FA. Réessayez dans quelques secondes.
twofa-error-crypto = Impossible de sécuriser le secret 2FA localement. Réessayez.

profile-export-chooser-title = Exporter la base chiffrée
profile-export-accept = Exporter
profile-export-invalid-destination = Destination invalide.
profile-export-invalid-path = Chemin invalide.
profile-export-recovery-key-failed = Impossible de générer la Recovery Key.
profile-export-success-title = Export .hvb
profile-export-success-body = Export terminé. Notez votre Recovery Key:

    { $key }
profile-export-failed = Échec de l'export .hvb.
profile-export-success-detail =
    Sauvegarde écrite et vérifiée.

    Fichier : { $path }
    Taille de la base : { $size } octets

    Conservez votre Recovery Key : sans elle, cette sauvegarde ne pourra pas être restaurée.
profile-export-verifier-unavailable = Impossible de lire l'empreinte de la Recovery Key pour ce compte.
profile-export-reentry-title = Confirmez votre Recovery Key
profile-export-reentry-body = Saisissez les 24 mots notes lors de la création de ce coffre.
profile-export-reentry-helper = Les mots sont séparés par des espaces et la casse est ignorée. HeelonVault ne les conserve jamais en clair.
profile-export-reentry-counter = { $count } / 24 mots
profile-export-reentry-confirm = Vérifier et exporter
profile-export-reentry-mismatch = Ces mots ne correspondent pas à la Recovery Key de ce coffre. L'export a été annulé.
profile-export-provision-title = Aucune Recovery Key sur ce coffre
profile-export-provision-body =
    Ce coffre ne possède pas d'empreinte de Recovery Key : l'export ne peut pas être rattaché à une clé existante.

    Une nouvelle Recovery Key va être générée. Toute clé conservée auparavant devient caduque et ne permettra pas de restaurer les sauvegardes futures.
profile-export-provision-confirm = Générer une nouvelle clé
profile-export-provision-failed = Impossible de générer et d'enregistrer une nouvelle Recovery Key.
profile-import-chooser-title = Importer des données CSV
profile-import-accept = Importer
profile-import-invalid-file = Fichier CSV invalide.
profile-import-invalid-path = Chemin CSV invalide.
profile-import-session-locked = Session verrouillée, reconnectez-vous.
profile-import-success-body = Import CSV terminé: { $count } secrets.
profile-import-failed = Échec de l'import CSV.
profile-import-preview-title = Aperçu de l'import
profile-import-preview-file = Fichier : { $file }
profile-import-preview-detected = Secrets détectés : { $count }
profile-import-preview-ready = Secrets importables : { $count }
profile-import-preview-confirm = Continuer l'import ?
profile-import-vault-label = Coffre de destination :
profile-import-progress-title = Import en cours
profile-import-progress-file = Fichier : { $file }
profile-import-progress-preparing = Préparation de l'import...
profile-import-progress-processing = Traitement : { $title }
profile-import-progress-default = Import des secrets en cours...
profile-import-progress-stats = Traites { $processed }/{ $total } • Importes { $imported } • Échecs { $failed }
profile-import-progress-completed = Import terminé
profile-import-progress-summary = Importes { $imported } secrets • { $failed } échec(s)
profile-import-result-title = Import terminé
profile-import-result-subtitle = Fichier source : { $file }
profile-import-result-summary = { $imported } importes • { $failed } en échec • { $duration }
profile-import-result-stat-total = Total des lignes
profile-import-result-stat-imported = Importées
profile-import-result-stat-failed = En échec
profile-import-result-reject-report = Rapport des rejets généré à : { $path }
profile-import-result-details-title = Éléments à revoir
profile-import-result-no-failures = Aucune ligne à revoir.
profile-import-summary-body = Import CSV terminé.

    Détectés : { $total }
    Importes : { $imported }
    Échecs : { $failed }
profile-import-summary-followup = Suivi manuel :
profile-import-summary-item = Ligne { $row } : { $title } — { $reason }
profile-import-summary-more = ... et { $count } de plus
profile-import-error-body = Import CSV impossible :

    { $error }

profile-language-title = Langue de l'interface
profile-language-subtitle = Appliquée immédiatement à toute l'interface
language-option-fr = Français
language-option-en = Anglais
main-list-unavailable-title = Liste indisponible
main-list-unavailable-description = Impossible de charger les secrets pour le moment. Réessayez dans un instant.
main-panic-tooltip = Fermeture d'urgence - Efface les données sensibles et ferme l'application
main-panic-label = Urgence
main-help-tooltip = Documentation en ligne
clipboard-indicator-idle = Aucun secret exposé par HeelonVault
clipboard-indicator-decrypting = Déchiffrement d'un secret pour la copie…
clipboard-indicator-password = Mot de passe dans le presse-papiers — effacé dans { $seconds } s
clipboard-indicator-login = Identifiant dans le presse-papiers — effacé dans { $seconds } s
clipboard-indicator-recovery = Phrase de récupération dans le presse-papiers — effacée dans { $seconds } s
clipboard-indicator-totp = Code TOTP dans le presse-papiers — effacé dans { $seconds } s
clipboard-indicator-clear-hint = Cliquer pour l'effacer maintenant.
main-panic-title = Fermeture d'urgence
main-panic-body = Les structures sensibles (clés, SecretBox) seront libérées par le système d'exploitation lors de la terminaison du processus.

    Cette action est irréversible.
main-panic-cancel = Annuler
main-panic-confirm = Effacer et quitter
secret-card-duplicate-badge = Doublon
secret-card-chip-search = Rechercher { $query }
secret-card-chip-more = +{ $count }
secret-card-usage-tooltip = { $count ->
    [0] Jamais copié
    [one] Copié 1 fois
   *[other] Copié { $count } fois
}
secret-card-health-badge = Santé
secret-card-incomplete-badge = Incomplet
secret-card-shared-badge = Partagé
secret-card-copy-password-tooltip = Copier le mot de passe
secret-card-copy-totp-tooltip = Copier le code TOTP
totp-ticker-tooltip = Code TOTP — nouveau code dans { $seconds } s
totp-ticker-reveal-tooltip = Afficher le code TOTP
totp-ticker-copy-tooltip = Copier le code TOTP
secret-card-copy-login-tooltip = Copier le login
secret-card-open-url-tooltip = Ouvrir dans le navigateur

profile-window-title = Mon profil
profile-section-security = Sécurité
profile-mkchange-title = Changement de la master key
profile-mkchange-description = Dérivation Argon2id sécurisée • Ne fermez pas cette fenêtre
profile-mkchange-step-verify = Vérification du mot de passe actuel
profile-mkchange-step-derive = Dérivation de la nouvelle clé (Argon2id)
profile-mkchange-step-store = Enregistrement sécurisé dans la base
profile-status-current-password-invalid = Mot de passe actuel invalide.
profile-status-email-conflict = Cet email est déjà utilisé.
profile-export-recovery-invalid = Recovery Key invalide : 24 mots attendus.
profile-export-recovery-dialog-title = Recovery Key — à noter maintenant
profile-export-recovery-dialog-body = Conservez cette phrase de récupération en lieu sûr avant de lancer l'export.
profile-export-recovery-dialog-helper = Sauvegardez votre clé via Copier, Imprimer ou Enregistrer (TXT).
profile-export-recovery-confirm = J'ai note
profile-export-admin-required-title = Droit admin nécessaire
profile-export-admin-required-body = Seul un utilisateur admin peut exporter la base de données.
profile-section-protection = Connexion et protection
profile-section-preferences = Préférences
profile-section-2fa-subtitle = Un code à usage unique en plus du mot de passe
profile-auto-lock-subtitle = Verrouille la session après une période d'inactivité
profile-auto-lock-never-confirm = Désactiver
profile-password-policy = Au moins { $min } caractères. Les espaces font partie du mot de passe. Après le changement, un code PIN actif doit être reconfiguré.
profile-status-password-too-short = Le nouveau mot de passe doit contenir au moins { $min } caractères.
profile-language-save-failed = La langue n'a pas pu être enregistrée. Réessayez.
profile-role-admin = Administrateur
profile-role-user = Utilisateur
profile-protection-title = Protection du compte : { $count } sur 3
profile-protection-2fa = Double authentification
profile-protection-pin = Code PIN
profile-protection-auto-lock = Verrouillage automatique
profile-protection-hint-complete = Les protections proposées par HeelonVault sont actives sur ce poste.
profile-protection-hint-missing = Activez les protections manquantes ci-dessous.

main-my-vaults-title = Mes coffres
main-create-vault-button = Nouveau coffre
main-create-vault-window-title = Créer un coffre
main-create-vault-name-placeholder = Nom du coffre (ex: pro)
main-create-vault-create = Créer
main-create-vault-error-empty-name = Entrez un nom de coffre.
main-create-vault-error-session-locked = Session verrouillée. Reconnectez-vous.
main-delete-vault-tooltip = Supprimer ce coffre
main-delete-vault-confirm-title = Supprimer le coffre
main-delete-vault-confirm-body = Voulez-vous vraiment supprimer le coffre "{ $name }" ? Cette action supprimera aussi tous les secrets qu'il contient.
main-delete-vault-confirm-cta = Supprimer
main-delete-vault-error-title = Suppression du coffre impossible
main-shared-with-me-title = Partages avec moi
main-vault-shared-tooltip = Coffre partagé
main-add-shared-denied-title = Ajout refusé
main-add-shared-denied-body = Vous devez être admin de ce coffre partagé pour ajouter un secret.
main-view-back = Retour


profile-export-copy = Copier
profile-export-print = Imprimer
profile-export-save-txt = Enregistrer (TXT)
profile-export-clipboard-unavailable = Presse-papier indisponible.
profile-export-copied = Recovery Key copiée (effacement dans 60 s).
profile-export-print-header = HeelonVault - Clé de Secours
profile-export-print-date = Date
profile-export-print-failed = Impossible de lancer l'impression.
profile-export-save-key-title = Enregistrer la Recovery Key (TXT)
profile-export-save-key-accept = Enregistrer
profile-export-save-key-invalid-file = Fichier TXT invalide.
profile-export-save-key-invalid-path = Chemin TXT invalide.
profile-export-save-key-saved = Recovery Key enregistrée en TXT.
profile-export-save-key-failed = Échec de l'enregistrement TXT.


## Aide à la recherche
main-search-scope-vault = Ce coffre
main-search-scope-vault-tooltip = Chercher dans le coffre sélectionné
main-search-scope-all = Tous les coffres
main-search-scope-all-tooltip = Chercher dans tous les coffres auxquels vous avez accès
main-search-everywhere = Chercher dans tous les coffres
main-search-help-tooltip = Aide sur la recherche
main-search-help-title = Aide à la recherche
main-search-help-no-prefix-title = Sans préfixe de champ
main-search-help-no-prefix-body = Cherche dans : titre, type, login, email, URL, notes, catégorie, tags, nom du coffre
main-search-help-prefix-title = Avec champ:valeur
main-search-help-fields = title/titre · login/user · email/mail · url/site · notes · category/cat · tag/tags · type · vault/coffre
main-search-help-examples = Ex : login:alice · coffre:perso · titre:gmail · url:google
main-search-help-fuzzy = ≈ Correspondance floue active — 1 faute de frappe tolérée
main-search-help-close = Fermer
main-vault-drag-tooltip = Glisser pour réorganiser les coffres

## PIN Déverrouillage rapide
pin-unlock-title = Déverrouillage rapide
pin-unlock-prompt = Saisissez votre code PIN pour déverrouiller la session.
pin-unlock-entry-placeholder = PIN (4–8 chiffres)
pin-unlock-button = Déverrouiller
pin-use-master-password = Utiliser la master key
pin-quit-application = Quitter l'application
pin-error-empty = Veuillez saisir votre PIN.
pin-error-wrong = PIN incorrect. { $remaining } tentative(s) restante(s).
pin-error-wrong-last = PIN incorrect. Dernière tentative — la session sera verrouillée.
pin-setup-title = PIN de déverrouillage rapide
pin-setup-description = Définissez un code PIN court pour déverrouiller rapidement votre session après le verrouillage automatique. Le PIN enveloppe votre master key en mémoire — il n'est jamais stocké sur disque.
pin-setup-length-hint = Le PIN doit contenir { $min }–{ $max } chiffres uniquement.
pin-setup-entry-placeholder = Nouveau PIN (4–8 chiffres)
pin-setup-confirm-placeholder = Confirmer le PIN
pin-setup-save = Enregistrer le PIN
pin-setup-disable = Désactiver le PIN
pin-setup-error-mismatch = Les PIN ne correspondent pas.
pin-setup-error-internal = Échec de la configuration du PIN
pin-status-active = PIN actif
pin-status-inactive = Sans PIN
pin-tooltip-secure = Session sécurisée par PIN — Expire dans { $remaining }
profile-pin-title = Code PIN de déverrouillage
profile-pin-hint = Déverrouille la session sans ressaisir le mot de passe maître
profile-pin-configure = Configurer…



login-error-generic = Erreur : { $error }

## Rapports d'audit signés et fermeture de la fenêtre
main-close-busy-title = Opération en cours
main-close-busy-body = Une opération sur les données est en cours. Attendez la fin avant de fermer la fenêtre.
add-edit-operation-in-progress = Attendez la fin de l'opération en cours avant d'ouvrir un autre éditeur.
    { $path }
    Mot de passe d'ouverture : heelonvault
vault-share-role-read = Lecture
vault-share-role-write = Écriture
vault-share-role-admin = Admin

## Indicateur de robustesse du mot de passe
password-hint-too-short = Trop court — minimum 12 caractères ({ $count } saisis)
password-hint-missing-categories = { $count ->
    [one] Ajoutez 1 catégorie de caractères manquante
    *[other] Ajoutez { $count } catégories de caractères manquantes
    }
password-hint-for-solid = 12 caractères + 4 catégories, ou 14 + 3 catégories, pour « Solide »
password-hint-for-robust = Ajoutez 1 catégorie ou allongez à 15 caractères pour « Robuste »
password-hint-score-good = Bien — évitez les suites prévisibles
password-hint-score-medium = Moyen — diversifiez davantage
password-hint-score-solid = Solide
password-hint-score-robust = Robuste — conforme ANSSI
password-hint-words = { $count ->
    [one] 1 mot
   *[other] { $count } mots
}
password-feedback-too-short = Trop court
password-feedback-similar = Trop proche d'un mot connu
password-feedback-repeats = Évitez les répétitions
password-feedback-sequence = Évitez les suites prévisibles
password-feedback-common = Mot de passe trop commun
password-feedback-add-symbols = Ajoutez des symboles et des chiffres
password-feedback-generic = Évitez les mots et motifs prévisibles

## Liste des secrets, éditeur, import CSV, badge PIN
main-no-vault-selected-title = Aucun coffre sélectionné
main-no-vault-selected-description = Sélectionnez un coffre dans la barre latérale pour afficher ses secrets.
main-vault-unavailable-title = Coffre non disponible
main-vault-unavailable-description = Le coffre sélectionné n'est plus accessible. Sélectionnez-en un autre.
add-edit-health-access = Accès données de santé
add-edit-delete-tooltip = Supprimer ce secret
add-edit-delete-button = Supprimer
profile-import-preview-error = Impossible de lire l'aperçu du fichier CSV :
    { $error }
profile-import-default-file-name = fichier CSV
profile-import-preflight = Vérification : { $ready } prêt(s), { $review } à revoir
pin-status-critical = PIN · { $minutes } min

## Types de secret (liste, corbeille, recherche)
secret-type-password = Mot de passe
secret-type-passphrase = Phrase de passe
secret-type-api-token = Token API
secret-type-ssh-key = Clé SSH
secret-type-secure-document = Document sécurisé
updates-title = Mises à jour de l’application
updates-description = Restez informé. Vous décidez quand télécharger et installer.
updates-automatic = Vérifier automatiquement
updates-privacy = Une fois par jour au démarrage, contacter GitHub pour vérifier la dernière version publique. GitHub reçoit votre adresse IP, mais aucune donnée de coffre, de compte ou de licence. Ce réglage s'applique à votre compte utilisateur sur cet ordinateur, pas à votre compte HeelonVault.
updates-idle = Prêt à vérifier
updates-checking = Recherche de mises à jour…
updates-current = Vous êtes à jour
updates-available = La version { $version } est disponible
updates-unavailable = Vérification indisponible. Vérifiez votre connexion et réessayez.
updates-storage-error = Impossible de lire ou d’enregistrer le réglage. Vérifiez l’accès au dossier de configuration et réessayez.
updates-installed = Version installée : { $version }
updates-check = Vérifier
updates-releases = Notes de version
updates-consent-title = HeelonVault à jour, à votre rythme
updates-enable = Activer la vérification
updates-not-now = Pas maintenant
updates-banner-body = Découvrez les nouveautés et les téléchargements sur la page GitHub officielle. Rien n’est installé automatiquement.
updates-download = Découvrir la version
updates-check-hint = Vérifier maintenant auprès de GitHub, même si la vérification automatique est désactivée.
updates-later = Plus tard

# Sauvegardes automatiques
auto-backup-toast-success = Sauvegarde automatique effectuée et vérifiée.
auto-backup-toast-partial = Sauvegarde locale effectuée ; copie sur le dossier miroir impossible (NAS non monté ?).
auto-backup-toast-failed = La sauvegarde automatique a échoué ; vos sauvegardes précédentes sont conservées.
auto-backup-toast-last-partial = La dernière sauvegarde automatique n'a pas pu être copiée sur le dossier miroir.
auto-backup-toast-last-failed = La dernière sauvegarde automatique a échoué ; vos sauvegardes précédentes sont conservées.
main-backups-nav = Sauvegardes
backups-title = Sauvegardes
backups-subtitle = Sauvegardes automatiques chiffrées, vérifiées, puis copiées dans vos dossiers miroirs.
backups-now = Sauvegarder maintenant
backups-running = Sauvegarde en cours…
backups-status-up-to-date = Sauvegardes à jour
backups-status-disabled = Sauvegardes automatiques désactivées
backups-status-never = Aucune sauvegarde pour l'instant
backups-status-overdue = Dernière sauvegarde trop ancienne
backups-status-mirror = Dernière copie sur le dossier miroir manquée
backups-status-failed = La dernière sauvegarde a échoué
backups-last-success = Dernière sauvegarde vérifiée : { $date }
backups-no-success = Aucune sauvegarde vérifiée pour l'instant.
backups-pill-failed = Échec
backups-pill-mirror = Miroir
backups-pill-overdue = En retard
backups-destinations-title = Destinations
backups-destinations-description = Chaque sauvegarde est d'abord écrite et vérifiée en local, puis copiée dans les dossiers miroirs. HeelonVault ne crée jamais un dossier miroir : s'il est absent (NAS non monté), la copie est reportée à la sauvegarde suivante.
backups-local-title = Dossier local
backups-open-folder = Ouvrir
backups-mirror-add-title = Ajouter un dossier miroir
backups-mirror-add-subtitle = Par exemple un dossier existant sur votre NAS (/mnt/…).
backups-mirror-add = Choisir…
backups-mirror-choose-title = Choisir un dossier miroir
backups-mirror-remove = Retirer ce dossier miroir
backups-mirror-checking = Vérification…
backups-mirror-ready = Disponible
backups-mirror-missing = Absent : partage non monté ?
backups-mirror-not-directory = Ce chemin n'est pas un dossier
backups-mirror-unreachable = Inaccessible
backups-schedule-title = Planification
backups-schedule-daily = Chaque jour, au déverrouillage
backups-schedule-close = À la fermeture, si modifié
backups-retention-title = Conservation
backups-retention-value = { $daily } quotidiennes · { $weekly } hebdomadaires · { $monthly } mensuelles, par destination
backups-health-title = Santé de la base
backups-health-empty = Disponible après la première sauvegarde.
backups-health-integrity = Intégrité
backups-health-references = Références
backups-health-content = Contenu
backups-health-content-value = { $secrets ->
        [one] { $secrets } entrée
       *[other] { $secrets } entrées
    } · { $vaults ->
        [one] { $vaults } coffre
       *[other] { $vaults } coffres
    } · { $users ->
        [one] { $users } compte
       *[other] { $users } comptes
    }
backups-health-size = Taille
backups-health-size-value = { $database } (journal { $wal })
backups-health-schema = Version du schéma
backups-ok = OK
backups-integrity-issues = Problèmes détectés : { $count }
backups-references-issues = Références orphelines : { $count }
backups-restore-test-title = Test de restauration
backups-restore-test-subtitle = Déchiffre la dernière sauvegarde dans une copie temporaire, la contrôle puis l'efface. La base active n'est pas touchée.
backups-restore-test = Tester
backups-restore-test-ok = Restauration vérifiée : { $secrets } entrées lisibles dans la sauvegarde du { $date }.
backups-restore-test-failed = Échec du test de restauration.
backups-restore-test-none = Aucune sauvegarde locale à tester.
backups-history-title = Historique
backups-history-empty = Aucune sauvegarde pour l'instant.
backups-history-mirrors = miroirs { $copied }/{ $total }
backups-history-no-mirror = local uniquement
backups-trigger-unlock = Déverrouillage
backups-trigger-close = Fermeture
backups-trigger-manual = Manuelle
backups-trigger-password-change = Changement de mot de passe
backups-outcome-success = Réussie
backups-outcome-partial = Locale seulement
backups-outcome-failed = Échec
backups-outcome-damaged = Base endommagée : sauvegarde refusée
backups-settings-save-failed = Impossible d'enregistrer les réglages de sauvegarde.
backups-schedule-description = Les sauvegardes tournent en arrière-plan, sans vous interrompre. Sans aucun déclencheur, seules les sauvegardes manuelles restent possibles.
backups-schedule-daily-subtitle = Quand la dernière sauvegarde date de plus de 24 h.
backups-schedule-close-subtitle = À la déconnexion, à la fermeture de la fenêtre ou au verrouillage, si le contenu a changé.
