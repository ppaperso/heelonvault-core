# Mise à jour et déploiement

Langue : FR | [EN](UPDATE_GUIDE.en.md)

Ce guide explique comment passer à une nouvelle version de HeelonVault, puis,
pour les administrateurs, comment réaliser une installation système sous Linux.
Pour une première installation sur un poste, voir
[QUICKSTART.fr.md](QUICKSTART.fr.md).

## Avant toute mise à jour

### Être averti d'une nouvelle version

Activez **Profil & Sécurité > Mises à jour de l'application > Vérifier
automatiquement** pour consulter la dernière version stable publiée sur GitHub,
au démarrage et au plus une fois par 24 heures. Sans consentement, aucun
contrôle automatique n'est effectué. **Vérifier** permet un contrôle ponctuel
même si cette option est désactivée.

Le bandeau **Découvrir la version** ouvre les notes et téléchargements officiels
dans votre navigateur ; **Plus tard** le masque pour la session de
l'application. Une connexion indisponible n'est jamais présentée comme une
absence de mise à jour. GitHub reçoit l'adresse IP, mais aucune donnée de
coffre, de compte ou de licence. L'application n'installe rien et ne vérifie pas
elle-même les paquets : les étapes ci-dessous restent nécessaires.

### Préparer l'installation

1. Faites un **export chiffré `.hvb`** de vos coffres depuis **Profil &
   Sécurité > Gestion des données**, et conservez-le hors du poste.
2. Notez la version installée (en-tête du [journal des
   modifications](CHANGELOG.md)) et lisez les sections des versions
   intermédiaires, en particulier les « Changements incompatibles ».
3. Fermez HeelonVault.

Les évolutions du schéma de base sont appliquées **automatiquement** au premier
lancement de la nouvelle version. Elles ne sont pas réversibles : revenir à une
version antérieure impose de restaurer une sauvegarde faite avant la mise à
jour.

Les mises à jour de dépendances de sécurité ne nécessitent pas, à elles seules,
de recréer vos coffres, de changer votre mot de passe maître ou de renouveler
votre phrase de récupération. Consultez le journal des modifications pour les
éventuelles opérations propres à une livraison. Installez le paquet corrigé sur
chaque poste : remplacer les fichiers ne met pas à jour un processus déjà en
cours.

## Mettre à jour un poste

Téléchargez et vérifiez le nouveau paquet comme pour une première installation
([sections 1 et 2](QUICKSTART.fr.md#1-télécharger) du démarrage rapide), puis :

<!-- markdownlint-disable MD013 -->

| Système | Procédure |
| ------- | --------- |
| Windows 11 | Lancez le nouveau `.msi`. Il remplace la version installée ; inutile de désinstaller d'abord. Un `.msi` plus ancien que la version installée est refusé. |
| macOS | Diffusion temporairement en pause : aucun nouveau DMG. Les anciens paquets ne sont pas recommandés en production ; voir le [statut macOS](QUICKSTART.fr.md#macos). |
| Linux (AppImage) | Remplacez l'ancien fichier `.AppImage` par le nouveau, puis rendez-le exécutable (`chmod +x`). |

<!-- markdownlint-enable MD013 -->

Vos données ne sont pas touchées par le remplacement de l'application : elles
vivent dans un dossier séparé (voir [Où sont mes données
?](QUICKSTART.fr.md#6-où-sont-mes-données-)).

### AppImage : données créées avec la version 2.0.0

L'AppImage 2.0.0 enregistrait sa base dans un dossier `data/` relatif au dossier
depuis lequel elle était lancée (souvent le dossier personnel :
`~/data/heelonvault-rust-dev.db`). Les versions suivantes utilisent
`~/.local/share/heelonvault/heelonvault-rust.db`. Au premier lancement, si ce
nouveau fichier n'existe pas encore, l'AppImage y **copie** automatiquement
l'ancienne base trouvée dans le dossier de lancement ou dans le dossier
personnel. L'ancien fichier est laissé en place : supprimez-le vous-même une
fois vos secrets vérifiés.

### Phrases secrètes des clés SSH

Les versions antérieures enregistraient la phrase secrète (passphrase) d'une
clé SSH sans chiffrement dans la base. Au premier déverrouillage après la mise
à jour, HeelonVault la chiffre avec la clé du coffre, avant la sauvegarde
automatique de déverrouillage. Les coffres partagés en lecture seule sont
traités lors de la connexion de leur propriétaire.

- Les sauvegardes faites **avant** la mise à jour contiennent encore ces
  phrases secrètes en clair : gardez-les protégées, ou supprimez-les une fois
  vos clés vérifiées.
- Une version antérieure n'affiche plus ces phrases secrètes, et les perd si
  vous enregistrez la clé avec elle. Pour revenir en arrière, restaurez la
  sauvegarde faite avant la mise à jour (voir
  [Revenir à la version précédente](#revenir-à-la-version-précédente)).

### Format des données chiffrées

Les versions antérieures chiffraient chaque valeur sans enregistrer son
emplacement. La première connexion après la mise à jour les convertit ; une
sauvegarde automatique peut suivre. Votre mot de passe maître et votre phrase de
récupération ne changent pas, et les sauvegardes existantes restent lisibles.

- Une version antérieure **ne peut plus ouvrir** une base convertie. Pour
  revenir en arrière, restaurez la sauvegarde faite avant la mise à jour (voir
  [Revenir à la version précédente](#revenir-à-la-version-précédente)).
- Supprimez les anciennes copies de la base devenues inutiles : elles restent à
  l'ancien format.
- Si une base contient plusieurs comptes, chacun est converti à la connexion de
  son propriétaire. Un compte encore au format le plus ancien (clé maître
  dérivée du mot de passe) dans une base multi-comptes garde toutefois son
  enveloppe d'origine : ses valeurs sont liées et revérifiées à chaque
  connexion, sans passage à une clé de compte.
- Une enveloppe de récupération au format v1 reste utilisable avec votre
  phrase, mais n'est convertie au nouveau format que lorsque vous la
  ressaisissez (réinitialisation par le parcours de récupération, ou export de
  sauvegarde après vérification de la phrase).

### Secrets TOTP des anciennes versions de développement

Les premières versions de développement pouvaient sceller un secret TOTP de
connexion avec une clé fixe publique. HeelonVault n'essaie jamais cette clé en
solution de repli. Si la version 3.0.0 est encore installée, connectez-vous une
fois avec elle avant la mise à jour : elle tente de migrer ces secrets à la
connexion. Vérifiez ensuite que le second facteur fonctionne. Si cette connexion
est impossible ou si la base refuse encore le second facteur, utilisez le
parcours de récupération avec la sauvegarde et la phrase correspondantes, puis
réactivez le TOTP. Ne réutilisez ni l'ancien QR code ni l'ancien secret Base32.

## Installation système Linux

Réservée aux administrateurs qui veulent une installation dans
`/opt/heelonvault` avec intégration au menu des applications, ou une base
partagée sur un serveur. Pour un poste individuel, l'AppImage suffit.

Les scripts d'installation détectent la distribution (famille Debian/Ubuntu ou
Fedora/RHEL/Rocky/AlmaLinux), installent les dépendances système et proposent
deux profils :

<!-- markdownlint-disable MD013 -->

| Profil | Base de données | Logs |
| ------ | --------------- | ---- |
| **Personnel** (défaut) | `~/.local/share/heelonvault/heelonvault-rust.db` | `~/.local/state/heelonvault/logs/` |
| **Entreprise** | `/var/lib/heelonvault/heelonvault-rust.db` | `/var/log/heelonvault/` |

<!-- markdownlint-enable MD013 -->

Le profil Personnel partage la base de l'AppImage : les deux peuvent coexister.

### Installer

Prérequis : un dépôt `heelonvault-core` au tag voulu et le binaire construit en
mode release, en tant qu'utilisateur (voir la [documentation de
développement](internal/DEVELOPMENT.fr.md)) :

```bash
cargo build --release -p heelonvault-app

# Aperçu, sans rien modifier
sudo env HEELONVAULT_DRY_RUN=1 ./scripts/install.sh

# Installation
sudo ./scripts/install.sh
```

Le script prend le binaire le plus récent entre `target/release/heelonvault` et
la racine du dépôt. Si `CARGO_TARGET_DIR` est défini (sudo ne le transmet pas),
indiquez-le :
`sudo env HEELONVAULT_BINARY="$CARGO_TARGET_DIR/release/heelonvault" ./scripts/install.sh`.
Il **refuse un binaire périmé** : version différente de celle des sources, ou
fichier source modifié après le build, comme après un `git pull`
(`HEELONVAULT_ALLOW_STALE_BINARY=1` pour passer outre).

Il vérifie ensuite l'intégrité du binaire si un fichier `heelonvault.sha256`
l'accompagne, copie l'application et ses migrations dans `/opt/heelonvault`,
génère le lanceur `run.sh` et l'entrée de menu `com.heelonvault.rust.desktop`.
Les scripts `install-ubuntu.sh` et `install-rhel.sh` permettent de forcer une
famille de distribution.

En profil Entreprise, le script ne configure que les chemins partagés : la
publication réseau (RDS, VDI, RemoteApp, bastion…) reste à votre charge. Placez
la base sur un stockage à faible latence, idéalement local au serveur
d'exécution.

### Mettre à jour

Fermez HeelonVault, puis depuis le dépôt au nouveau tag :

```bash
cargo build --release -p heelonvault-app
sudo ./scripts/install.sh
```

La même commande installe ou met à jour. Pour une mise à jour, le script :

1. affiche la version installée et celle qui va la remplacer, et propose par
   défaut le profil actuel (Personnel ou Entreprise) ;
2. refuse de continuer si HeelonVault est ouvert ;
3. installe les dépendances système, puis sauvegarde les bases détectées dans
   `/var/backups/heelonvault`
   (`heelonvault_user_<utilisateur>_backup_AAAAMMJJ_HHMMSS.db` ou
   `heelonvault_enterprise_backup_AAAAMMJJ_HHMMSS.db`) avec une copie cohérente
   (`sqlite3 .backup`) dont l'intégrité est vérifiée ; une sauvegarde invalide
   interrompt tout ;
4. prépare la nouvelle version à côté de l'ancienne (`/opt/heelonvault.new`),
   puis l'échange avec elle en une seule opération ;
5. en cas d'erreur après l'échange (icônes, lanceur, validation), **restaure
   automatiquement la version précédente**.

Jusqu'à l'étape 4, un échec laisse l'installation existante intacte. Les bases
ne sont jamais modifiées par le script : seule l'application les migre, à son
premier lancement.

Contrôle après mise à jour :

```bash
test -x /opt/heelonvault/heelonvault && test -x /opt/heelonvault/run.sh \
  && echo OK
stat -c "%a %n" ~/.local/share/heelonvault/heelonvault-rust.db   # attendu : 600
```

### Revenir à la version précédente

```bash
# 1. Réinstaller la version précédente (dépôt au tag précédent, binaire correspondant)
sudo ./scripts/install.sh

# 2. Restaurer la sauvegarde faite avant la mise à jour
ls -lth /var/backups/heelonvault/
cp /var/backups/heelonvault/<sauvegarde>.db ~/.local/share/heelonvault/heelonvault-rust.db
```

### Désinstaller

```bash
sudo ./scripts/remove.sh
```

Les données et les sauvegardes ne sont supprimées que si vous le confirmez
explicitement.

## Migration depuis l'ancienne version Python (0.4)

HeelonVault ne lit ni ne modifie jamais les données de l'ancienne application
Python. Pour les reprendre, exportez-les en CSV, puis importez ce fichier depuis
**Profil & Sécurité > Gestion des données > Importer des données (CSV)** :

```bash
# Données dans le dossier par défaut (~/.local/share/passwordmanager), profil donné
./scripts/export-legacy-v0.4-to-csv.py --profile <profil> --output legacy_export.csv

# Ou chemins explicites (déploiement partagé, par exemple sous /var/lib/heelonvault-shared)
./scripts/export-legacy-v0.4-to-csv.py \
  --db-path <chemin>/passwords_<profil>.db \
  --salt-path <chemin>/salt_<profil>.bin \
  --output legacy_export.csv
```

Le fichier CSV contient vos mots de passe **en clair** : supprimez-le de façon
sûre dès l'import terminé.
