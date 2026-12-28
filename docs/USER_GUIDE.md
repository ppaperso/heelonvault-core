# Guide utilisateur

Langue : FR | [EN](USER_GUIDE.en.md)

HeelonVault conserve vos secrets dans une base locale. Ce guide suit les tâches
du quotidien ; les actions visibles dépendent de votre rôle et des droits sur
le coffre.

**Linux est la plateforme prioritaire, suivie de Windows 11.** Le développement
et la diffusion macOS sont temporairement en pause en raison de problèmes de
contrôles de fenêtres et de presse-papiers. Aucun nouveau DMG n'est publié ; les
anciens ne sont pas recommandés en production. Voir le [statut des
plateformes](QUICKSTART.fr.md).

Les captures montrent des composants de production d'une interface antérieure
sous Linux, montés
dans des scénarios de test avec une base de démonstration et des données
fictives, pas dans une session utilisateur réelle. Les indicateurs d'édition et
de licence visibles sur ces images ne sont plus présents. Les vues de coffre et
d'édition illustrent leurs composants, sans reproduire nécessairement toute la
fenêtre ni tous les éléments de son en-tête. L'apparence, les sélecteurs de
fichiers et certaines intégrations peuvent différer sous Windows et macOS : ces
captures ne constituent pas une validation sur ces plateformes.

## Démarrer

1. Ouvrez HeelonVault depuis le lanceur de votre système.
2. Au premier démarrage, suivez l'assistant pour créer le compte administrateur
   initial et choisir un mot de passe maître fort.
3. Notez la **phrase de récupération de 24 mots**, dans l'ordre, sur un support
   sûr séparé de votre ordinateur. Ne la partagez pas.
4. Terminez l'assistant, puis connectez-vous avec le compte créé. La création du
   compte n'ouvre pas automatiquement une session.
5. Sélectionnez un coffre ou créez-en un avant d'ajouter vos secrets.
6. Depuis **Profil & Sécurité**, exportez une sauvegarde chiffrée `.hvb` et
   conservez-la hors de cet ordinateur.

**À préparer dès maintenant :** la phrase protège la récupération, mais ne
contient pas vos données. Pour le parcours de récupération proposé à la
connexion, il faut **le fichier `.hvb` et la phrase qui lui correspond**. Voir
[Sauvegarder et restaurer](#importer-sauvegarder-et-restaurer).

Aux connexions suivantes, saisissez votre identifiant et votre mot de passe
maître. Si la double authentification est activée, fournissez aussi le code TOTP
de votre application d'authentification.

## Se repérer dans l'interface

- **En-tête de la fenêtre :** l'indicateur du presse-papiers, l'aide, le bouton
  d'urgence et l'utilisateur connecté.
- **Barre latérale :** sélectionner un coffre, filtrer par **type** de secret
  (mots de passe, tokens API, clés SSH, documents) ou par catégorie, ouvrir la
  **Corbeille**, le centre de sécurité et le profil.
- **Panneau des secrets :** en tête, la recherche, sa portée (**Ce coffre** ou
  **Tous les coffres**) et le bouton **Nouveau secret** ; dessous, les filtres
  d'état, le tri, le choix cartes ou liste, puis les secrets du périmètre
  sélectionné. Tous ces éléments ne figurent pas nécessairement dans les
  captures de composants.
- **Pages d'édition et de profil :** travailler sans perdre la navigation
  latérale, puis revenir aux entrées.

Les modes **cartes** et **liste** affichent les mêmes secrets et conservent la
logique de recherche et de filtrage. Choisissez les cartes pour parcourir
visuellement, la liste pour une vue plus compacte.

![Coffre de démonstration en mode
cartes](images/user-guide/fr/dashboard-grid.png)

![Les mêmes entrées en mode liste](images/user-guide/fr/dashboard-list.png)

## Créer et utiliser les quatre types de secrets

### Ajouter une entrée

1. Choisissez le coffre de destination, puis **Nouveau secret**, en haut à
   droite du panneau des secrets (ou `Ctrl+N`). Un coffre vide
   propose directement **Créer un secret**. Sur un coffre partagé, seul un
   administrateur du coffre peut ajouter un secret : le bouton reste grisé pour
   les autres membres.
2. Sélectionnez le type et renseignez le titre ainsi que la valeur requise.
3. Complétez les champs utiles : identifiant, URL, notes, catégorie, tags ou
   validité, selon le formulaire.
4. Enregistrez, puis vérifiez que l'entrée apparaît dans le bon coffre.

La **catégorie** (une seule, par exemple « Travail ») et les **tags** (jusqu'à
5, par exemple « prod », « client-a ») servent à retrouver vos secrets ; ils
sont indépendants du type. Tapez pour choisir une valeur déjà utilisée dans les
coffres affichés ou en créer une : Entrée, Tab ou une virgule la transforment en
pastille, la croix ou Retour arrière la retirent. Le bouton **?** rappelle leur
usage. Sur le tableau de bord, la catégorie et les premiers tags s'affichent en
pastilles sur chaque carte (la catégorie et un compteur « +N » en mode liste) ;
cliquez sur une pastille pour lancer la recherche correspondante, par exemple
`tag:prod`. Vous pouvez aussi les rechercher directement avec `category:` et
`tag:`.

<!-- markdownlint-disable MD013 -->

| Type | À renseigner | Point d'attention |
| --- | --- | --- |
| **Mot de passe** | Mot de passe ou phrase de passe, identifiant et informations du compte | Utilisez le générateur et l'indicateur de robustesse ; préférez une valeur unique par service. |
| **Token API** | Token et fournisseur | Modifier le token dans HeelonVault ne le renouvelle pas chez le fournisseur. |
| **Clé SSH** | Clé privée ; clé publique et phrase secrète si nécessaires, **Importer depuis un fichier…** pour les remplir depuis un fichier de clé existant (le `.pub` situé à côté de la clé privée est récupéré automatiquement), ou **Générer…** pour créer une paire ed25519 from scratch (passphrase et commentaire optionnels) | Ne confondez pas la clé publique à distribuer avec la clé privée à protéger. Une clé chiffrée exige sa passphrase : l'éditeur affiche un badge **Clé chiffrée** / **Non chiffrée** dès que la clé est collée, importée ou générée, ne propose la passphrase que si elle peut servir et signale une passphrase refusée directement sous son champ. |
| **Document sécurisé** | Fichier choisi avec **Parcourir…** (ou chemin collé) ; type MIME proposé automatiquement | Le contenu du fichier est **chiffré dans le coffre** (10 Mo maximum). Les exécutables, scripts, fichiers Office à macros, raccourcis et images disque sont refusés, y compris s'ils sont renommés. **Exporter…** écrit une copie déchiffrée : supprimez-la après usage. |

<!-- markdownlint-enable MD013 -->

### Générer un mot de passe ou une phrase de passe

Au-dessus du champ, choisissez **Mot de passe** (suite de caractères aléatoires)
ou **Phrase de passe** (suite de mots aléatoires, plus facile à retenir et à
taper). Ce choix est enregistré avec l'entrée : il sert à distinguer les deux
sur le tableau de bord et dans la recherche.

Le bouton **Générer** ouvre le générateur, qui propose aussitôt une valeur :

- **Mot de passe** : longueur, familles de caractères (minuscules, majuscules,
  chiffres, symboles) et exclusion des caractères ambigus (`l`, `I`, `O`, `0`,
  `1`). Au moins un caractère de chaque famille cochée est garanti.
- **Phrase de passe** : nombre de mots, langue (anglais, ou français sans
  accents pour une saisie facile sur tous les claviers), séparateur, majuscules,
  chiffres et symboles ajoutés.

L'aperçu colore les chiffres et les symboles pour faciliter la lecture. La
robustesse est affichée en bits d'entropie, avec le niveau de l'ANSSI (moins de
64 bits : très faible ; 64 à 80 : faible ; 80 à 100 : moyen ; 100 et plus :
fort). Le générateur ne descend jamais sous **80 bits**, le minimum recommandé
par la CNIL pour un mot de passe utilisé seul : la longueur ou le nombre de mots
minimum s'ajuste aux options choisies. Les réglages par défaut dépassent 100
bits.

**Régénérer** propose une autre valeur ; **Utiliser cette valeur** la place dans
le champ. L'aperçu n'est pas enregistré tant qu'il n'est pas appliqué : utilisez
la valeur ou fermez le générateur avant d'enregistrer. Si le champ contient déjà
une valeur différente, l'application demande confirmation avant de la remplacer.
Les derniers réglages utilisés sont mémorisés sur cet ordinateur (jamais la
valeur générée). Quand une valeur générée est enregistrée, ses réglages le sont
aussi : en modification, le générateur les reprend pour renouveler la valeur.

En modification, laissez le champ vide pour conserver la valeur actuelle, ou
saisissez ou générez une valeur de remplacement. Pour changer de type, une
nouvelle valeur est également nécessaire. Enregistrez, puis modifiez le mot de
passe sur le site concerné : HeelonVault ne le fait pas à votre place. Pour
déplacer une entrée et changer son mot de passe, procédez en deux étapes.

Seule la valeur actuelle est copiée. Les dix valeurs précédentes sont
conservées chiffrées avec l'entrée et ne peuvent pas être réutilisées pour
celle-ci. L'historique commence au premier remplacement : les valeurs plus
anciennes ne peuvent pas être reconstituées. Il suit l'entrée lors d'un
déplacement et figure dans les sauvegardes chiffrées du coffre.

Vous pouvez toujours saisir ou coller une valeur vous-même, par exemple pour
respecter les règles d'un site. L'indicateur de robustesse affiche alors les
familles de caractères présentes, ou le nombre de mots pour une phrase de passe.
À partir de 20 caractères, les familles de caractères ne sont plus exigées, mais
quelques mots courants accolés restent signalés comme faibles.

![Édition d'un mot de passe fictif](images/user-guide/fr/editor-password.png)

![Édition d'un token API fictif](images/user-guide/fr/editor-api.png)

![Édition d'une clé SSH fictive](images/user-guide/fr/editor-ssh.png)

![Document sécurisé : fichier choisi puis chiffré dans le
coffre](images/user-guide/fr/editor-document.png)

Une entrée **Document sécurisé** créée avant l'import chiffré ne contient que
le chemin du fichier. Ouvrez-la et choisissez le fichier pour le chiffrer dans
le coffre.

### Consulter, copier et modifier

Ouvrez une entrée pour la modifier. Utilisez les actions de copie plutôt que
d'afficher durablement une valeur sensible. La copie d'un mot de passe le
déchiffre à la demande et revérifie l'accès au coffre.

L'action **Exporter…** d'une clé SSH (visible en modification, sur la ligne de
la clé publique) écrit la paire vers le dossier choisi — `~/.ssh` par défaut —
sans jamais écraser un fichier existant : la clé privée est créée en `0o600`,
la ligne publique `.pub` en `0o644`, et un refus (fichier existant, lien
symbolique) est signalé. La clé privée n'est déchiffrée qu'au moment de
l'export ; une clé protégée par une passphrase reste chiffrée sur disque.

Pendant un enregistrement ou une suppression, l'éditeur reste désactivé jusqu'au
résultat. Attendez la fin avant d'ouvrir un autre éditeur ou de fermer la
fenêtre. En cas d'échec, le formulaire reste disponible pour corriger les
informations ou réessayer.

**Ctrl+S** enregistre avec la même validation que le bouton Enregistrer. Le
formulaire devient modifiable après son chargement initial. **Modifications non
enregistrées** disparaît si vous rétablissez les valeurs initiales. Retour,
Annuler, ouverture d'un autre éditeur, navigation latérale et fermeture
demandent confirmation avant abandon ; **Continuer la modification** est le
choix par défaut et ne change ni coffre sélectionné ni filtres. **Abandonner les
modifications** quitte sans enregistrer.

Le verrouillage de sécurité reste prioritaire : il abandonne le brouillon sans
confirmation. Aucun brouillon n'est écrit sur disque ni restauré au
déverrouillage. Un enregistrement déjà lancé peut se terminer, mais son résultat
tardif ne peut ni rouvrir l'éditeur ni faire naviguer la session verrouillée.

L'indicateur du presse-papiers signale les copies suivies par HeelonVault et
leur délai d'effacement ; cliquez dessus pour effacer immédiatement. Il ne
garantit ni l'absence de secrets ailleurs en mémoire, ni l'effacement des
historiques de presse-papiers ou des copies déjà effectuées par d'autres
applications.

Une date de validité aide à repérer les entrées à renouveler : elle ne révoque
pas les identifiants chez le service externe. Changez d'abord le secret sur ce
service, puis mettez l'entrée à jour.

### Enregistrer le code TOTP d'un site

Quand un site active la double authentification, il affiche un QR code et, le
plus souvent, un lien « saisir la clé manuellement ». Dans l'éditeur d'un mot de
passe, collez cette clé secrète (base32, espaces acceptés) ou le lien complet
`otpauth://totp/…` dans le champ **Code TOTP**. Le code courant s'affiche en
direct sous le champ, avec son compte à rebours : saisissez-le sur le site pour
terminer l'activation, puis enregistrez l'entrée.

La carte de l'entrée, en grille comme en liste, affiche alors un cercle qui se
vide au rythme du code (30 secondes le plus souvent), avec les secondes
restantes au centre, et le code masqué `••• •••`. Cliquez sur le code pour
l'afficher : il reste visible jusqu'à son expiration, puis se masque de
nouveau. Cliquez une seconde fois pour le copier. À 9 secondes ou moins, le
cercle et le code passent en rouge et le code pulse : mieux vaut attendre le
suivant. Le bouton horloge copie directement le code du moment. Le
presse-papiers est effacé après son délai habituel, indépendamment de la
validité du code. Sont acceptés les codes temporels de 6 à 8 chiffres en SHA-1,
SHA-256 ou SHA-512 ; les codes à compteur (HOTP) sont refusés.

La clé est chiffrée avec la clé du coffre, comme le mot de passe, et suit
l'entrée lors d'un déplacement. En modification, elle n'est préremplie que si
l'option **Afficher le secret actuel dans l'éditeur** est active. Sinon,
laissez le champ vide pour la conserver, collez une nouvelle clé pour la
remplacer ou cochez **Supprimer le TOTP**.

Garder le mot de passe et le code TOTP dans le même coffre est pratique, mais
réduit la séparation des deux facteurs : quiconque ouvre ce coffre dispose des
deux. Pour les comptes les plus sensibles, gardez le second facteur sur un
appareil distinct, et conservez les codes de secours fournis par le site.

### Supprimer ou retrouver une entrée supprimée

Une suppression place le secret dans la **corbeille** ; la notification qui
suit propose **Voir la corbeille**. L'entrée **Corbeille** de la barre latérale,
sous les catégories, affiche le nombre de secrets en attente et ouvre la liste
dans le panneau principal : type, identifiant, coffre d'origine et date de
suppression de chaque secret. **Restaurer** le remet dans son coffre ;
**Supprimer définitivement** (icône de corbeille) l'efface après confirmation.
**Vider la corbeille** efface les secrets supprimés de tous vos coffres. Ces
deux actions sont irréversibles dans la base courante ; une éventuelle
sauvegarde antérieure constitue un autre recours.

## Rechercher et organiser

La barre de recherche se trouve en tête du panneau des secrets. Elle porte par
défaut sur le **coffre actif** (**Ce coffre**) ; choisissez **Tous les coffres**
pour chercher dans les coffres auxquels vous avez accès. Le texte du champ
rappelle la portée. Quand rien ne correspond dans le coffre, **Chercher dans
tous les coffres** élargit la recherche en un clic. `Échap` vide la recherche.
Une recherche ne donne aucun droit supplémentaire.

La liste indique si le chargement est complet, partiel ou indisponible. En cas
de résultats partiels, le bandeau compte les coffres inaccessibles et les
entrées illisibles : ils sont exclus de la liste affichée et de ses compteurs
d'audit. Les compteurs d'audit (mots de passe faibles, doublons) et les
pastilles d'état (non conformes, incomplets, jamais utilisés) sont masqués quand
ils valent zéro : dans cet état, un compteur absent ou nul ne prouve **pas** que
les coffres sont vides ou sans problème de sécurité. Utilisez **Réessayer le
chargement** après avoir résolu les problèmes d'accès ou de données. Un résultat
vide complet et un échec de chargement ont des messages distincts. Le résumé des
filtres indique les entrées affichées/chargées, le type et le filtre d'audit
sélectionnés, ainsi que l'activation d'une recherche. Retirez les filtres avant
de conclure qu'aucune entrée ne correspond. Pendant un rechargement, les
anciennes entrées et actions de copie sont retirées et les compteurs affichent
`-` ou sont masqués, sans jamais afficher zéro ; un résultat tardif d'un ancien
périmètre ou d'une session verrouillée ne peut pas repeupler la liste.

Les termes simples recherchent dans le titre, l'identifiant, l'e-mail, l'URL,
les notes, la catégorie, les tags, le type et le nom du coffre. La recherche
ignore la casse et normalise notamment les accents courants ; une légère
tolérance aux fautes s'applique aux termes suffisamment longs. Elle ne recherche
pas dans les valeurs secrètes déchiffrées.

<!-- markdownlint-disable MD013 -->

| Exemple | Usage |
| --- | --- |
| `messagerie` | Retrouver un terme dans les informations de l'entrée |
| `email:exemple.fr` | Limiter le terme au champ e-mail |
| `tag:travail` | Chercher dans les tags |
| `type:api` | Chercher un type de secret |
| `type:passphrase` ou `type:phrase` | Lister les phrases de passe |
| `type:totp` | Lister les entrées avec un code TOTP |
| `coffre:équipe` | Restreindre au nom du coffre dans le périmètre chargé |
| `title:portail login:alice` | Combiner des critères |
| `#sante` ou `#health` | Retrouver les accès liés à la santé (services médicaux, assurance maladie…), pas les alertes de sécurité |

<!-- markdownlint-enable MD013 -->

Les préfixes `url:`, `notes:` et `category:` sont également disponibles. Dans la
barre latérale, la section **Types** sépare **Mots de passe** et **Phrases de
passe** ; sur le tableau de bord, une phrase de passe porte une pastille
**Phrase de passe** qui lance cette recherche au clic. Combinez la recherche
avec les filtres, le tri et le choix du coffre ; en cas de résultat vide,
retirez d'abord les filtres et vérifiez le périmètre.

![Recherche sur des entrées de démonstration](images/user-guide/fr/search.png)

**Raccourcis :** `Ctrl+N` crée un secret et `Ctrl+F` place le curseur dans la
recherche. Quand la liste des secrets a le focus, les flèches déplacent la
sélection ; `Ctrl+C` copie le mot de passe, `Ctrl+L` l'identifiant et `Ctrl+U`
ouvre l'URL lorsque l'action existe. La touche Commande peut remplacer Ctrl
selon la plateforme. Ces actions ne doivent pas détourner la saisie dans un
formulaire.

## Examiner le centre de sécurité

1. Ouvrez le **Centre de sécurité**.
2. Lancez **Analyser mes coffres** ; vous pouvez annuler l'analyse.
3. Consultez les constats, leur coffre d'origine et la couverture de l'analyse.
4. Ouvrez une entrée concernée pour préparer la correction, puis relancez
   l'analyse après modification.

![Centre de sécurité avec constats
fictifs](images/user-guide/fr/security-center.png)

Le centre de sécurité illustré utilise un scénario de démonstration distinct de
celui du coffre. Ses constats ne correspondent donc pas aux compteurs des
captures du coffre, qui peuvent afficher zéro ; il ne s'agit pas d'une même
analyse avant et après correction.

L'analyse est **locale, sans requête réseau**, sur les coffres accessibles. Elle
repère notamment les mots de passe faibles ou réutilisés, les expirations
dépassées ou proches, les dates ou métadonnées invalides, les valeurs illisibles
et les URL nécessitant votre attention.

Un coffre indisponible ou un mot de passe illisible rend la couverture
incomplète : cela ne signifie pas que les données manquantes sont saines.
L'absence de constat n'est ni une preuve d'absence de compromission, ni une
certification de conformité.

Pour corriger un mot de passe réutilisé, un token expiré ou une clé exposée,
**effectuez d'abord le changement ou la révocation sur le service concerné**,
puis actualisez HeelonVault. Changer seulement l'entrée locale ne protège pas le
compte distant.

## Gérer le compte, la session et la récupération

### Régler le profil

Ouvrez **Profil & Sécurité** pour modifier les informations proposées, changer
le mot de passe maître, choisir la langue et régler les protections.
L'identifiant de connexion n'est pas modifiable. La langue s'applique
immédiatement à l'interface.

![Profil et protections de session](images/user-guide/fr/profile-community.png)

Pour changer le mot de passe maître, saisissez le mot de passe actuel, le
nouveau et sa confirmation. Après réussite, vérifiez le statut du PIN : il reste
valide si la clé du compte n'a pas changé ; si l'application annonce sa
désactivation après un changement de clé, configurez-le à nouveau.

### Verrouiller et utiliser le PIN

- Choisissez un verrouillage automatique après **1, 5 ou 30 minutes**
  d'inactivité. **Jamais** le désactive après avertissement ; évitez ce réglage
  sur un poste laissé sans surveillance.
- Configurez un **PIN de 4 à 8 chiffres**, confirmé deux fois, pour le
  déverrouillage rapide.
- Le bouton PIN en haut à droite et la section **Profil & Sécurité** permettent
  tous deux de le configurer ou de le désactiver. Leur statut et la coche PIN du
  récapitulatif des protections se mettent à jour ensemble, y compris à
  l'expiration du cache.
- Le PIN protège un cache de clé **uniquement en mémoire**, jamais enregistré
  sur disque. Il ne remplace pas le mot de passe maître pour un nouveau
  démarrage.
- Le cache expire au plus tard **12 heures après sa création** ; les
  déverrouillages ne prolongent pas ce délai. Après **3 erreurs**, il est
  supprimé et la connexion complète est requise.
- Avec un cache valide, le verrouillage automatique et l'action de déconnexion
  peuvent afficher l'écran PIN. Pour revenir à la connexion complète, choisissez
  **Utiliser le mot de passe maître** sur cet écran ; pour quitter, utilisez
  l'action de fermeture de l'application.

Un PIN n'est ni une phrase de récupération ni une sauvegarde. Ne comptez pas
dessus après fermeture de l'application.

### Activer la double authentification

Dans la section **Authentification à deux facteurs (TOTP)** :

1. Choisissez **Activer**.
2. Scannez le QR code avec votre application d'authentification, ou saisissez le
   secret Base32.
3. Entrez un code à **6 chiffres** pour confirmer l'activation.

Conservez un accès sûr à votre authentificateur. Le QR code et le secret Base32
sont sensibles. La désactivation demande une confirmation dans le profil.

### Préparer une récupération de compte

Distinguez ces trois éléments :

<!-- markdownlint-disable MD013 -->

| Élément | Sert à… | Ne remplace pas… |
| --- | --- | --- |
| Mot de passe maître | Ouvrir normalement votre compte | Une sauvegarde des données |
| Phrase de récupération de 24 mots | Déchiffrer la sauvegarde correspondante et permettre la récupération de la clé du compte qu'elle contient | Le fichier `.hvb` lui-même |
| Sauvegarde `.hvb` | Conserver un instantané chiffré de la base | La phrase nécessaire pour l'ouvrir |

<!-- markdownlint-enable MD013 -->

La phrase seule ne recrée pas une base perdue. Le parcours disponible à la
connexion **restaure une sauvegarde** et fixe un nouveau mot de passe ; ce n'est
pas une réinitialisation sur place du compte courant.

Si l'application signale qu'une phrase doit être rattachée à la clé du compte,
suivez l'instruction d'export depuis le profil. Un administrateur peut ainsi
produire une nouvelle sauvegarde récupérable. Gardez les phrases associées à
leurs sauvegardes.

## Importer, sauvegarder et restaurer

### Importer des mots de passe depuis un CSV

Depuis **Profil & Sécurité → Données → Import CSV** :

1. Choisissez un CSV dont l'en-tête contient les **sept colonnes** suivantes,
   chacune présente même si certaines valeurs sont vides :

   ```csv
   name,url,username,password,notes,category,tags
   Portail démo,https://example.com,alice-demo,mot-de-passe-fictif,Exemple,Travail,demo
   ```

2. Vérifiez l'aperçu et choisissez explicitement le **coffre de destination**,
   sur lequel vous devez disposer des droits d'écriture.
3. Confirmez l'import et attendez la progression.
4. Lisez le bilan : lignes importées, échecs et raisons. Corrigez seulement les
   lignes rejetées avant de réessayer.

Cet import crée des entrées **Mot de passe**, pas les quatre types de secrets.
Les champs `name`, `username` et `password` doivent être renseignés. Les limites
sont **10 Mio** et **10 000 lignes de données**. Un export d'un autre
gestionnaire peut nécessiter une adaptation des colonnes ; il n'est pas accepté
automatiquement dans son format d'origine.

Le traitement tolère des erreurs par ligne : une partie des entrées peut déjà
être créée malgré des échecs. Relancer tout le fichier peut créer des doublons.
Certains rejets de structure produisent un rapport `csv_import_rejects_*.txt`
dans le répertoire des journaux ; le bilan indique son chemin lorsqu'il existe.

**Le CSV contient des secrets en clair.** Protégez-le pendant le transfert, puis
supprimez les copies inutiles et tenez compte des sauvegardes du système.

### Exporter une sauvegarde chiffrée

L'export `.hvb` est réservé au rôle **administrateur**. Il couvre **toute la
base**, pas seulement le coffre actif ni les
seules entrées affichées.

![Section Données du profil : import CSV et sauvegarde
chiffrée](images/user-guide/fr/profile-community-data.png)

1. Dans le profil, ouvrez **Sauvegarde chiffrée (.hvb)**.
2. Suivez la vérification de la phrase : si elle existe déjà, l'application vous
   demande de la ressaisir ; sinon, elle propose d'en générer une nouvelle à
   consigner.
3. Choisissez le fichier de destination et attendez la confirmation de réussite.
4. Conservez le fichier et sa phrase sur des supports séparés et sûrs. Faites
   régulièrement de nouveaux exports.

Si une nouvelle phrase est générée, ne présumez pas qu'une ancienne ouvrira les
futurs exports. Gardez les anciennes associations fichier/phrase pour les
sauvegardes déjà créées.

Copier, imprimer ou enregistrer la phrase en TXT crée une autre copie sensible :
le TXT n'est pas une sauvegarde chiffrée. Un export `.hvb` contient les
documents chiffrés dans le coffre, mais pas les fichiers simplement référencés
par un chemin dans les anciennes entrées **Document sécurisé**.

### Restaurer et choisir un nouveau mot de passe

**Attention : ce parcours remplace la base utilisée par l'application ; il ne
fusionne pas les secrets.** Préservez les données actuelles avant de continuer.
Les changements postérieurs à la sauvegarde ne seront pas récupérés.

1. Depuis l'écran de connexion, choisissez **Récupérer ma base**.
2. Sélectionnez la sauvegarde et entrez sa phrase de **24 mots**.
3. Choisissez un nouveau mot de passe maître fort et confirmez-le.
4. Lancez **Restaurer et redémarrer**, puis reconnectez-vous après redémarrage.
5. Lisez les avertissements éventuels sur les secrets illisibles ou les coffres
   ignorés. Vérifiez aussi l'état de la double authentification : elle peut être
   conservée ; si l'application annonce sa désactivation, réactivez-la.

La récupération avec nouveau mot de passe prend en charge les sauvegardes
**contenant un seul compte**. Une sauvegarde multi-comptes peut être exportée,
mais n'est pas prise en charge par ce parcours de connexion. Une sauvegarde de
compte au format à clé de compte doit aussi contenir son enveloppe de
récupération ; un ancien fichier qui en est dépourvu ne devient pas récupérable
simplement parce que vous connaissez une phrase.

La restauration est préparée dans une base distincte avant remplacement. Une
phrase incorrecte, un fichier altéré ou un format incompatible provoque une
erreur : ne supprimez pas l'original et ne multipliez pas les essais sur des
données irremplaçables.

## Gérer les mises à jour et le réseau facultatif

### Chercher une mise à jour

Dans **Profil & Sécurité → Mises à jour**, choisissez **Vérifier maintenant**.
La vérification manuelle fonctionne même si les vérifications automatiques sont
désactivées.

Si vous les autorisez, les vérifications automatiques contactent GitHub au
démarrage, **au plus une fois par jour**. Le réglage s'applique à votre compte
utilisateur sur cet ordinateur (chaque utilisateur d'un poste partagé décide
pour lui-même), pas à votre compte HeelonVault. GitHub reçoit votre adresse IP,
mais aucune donnée de coffre, de compte ou de licence n'est envoyée par cette
vérification.

![Consentement initial aux vérifications de mise à jour et contrôle
manuel](images/user-guide/fr/updates-consent.png)

![Notification de mise à jour de démonstration : version simulée, aucune version
réelle annoncée](images/user-guide/fr/updates-available.png)

La version affichée dans cette capture est **simulée pour le test** : elle
n'annonce aucune publication réelle.

Quand une mise à jour est proposée, ouvrez les notes et téléchargements de la
publication officielle, puis utilisez le mode d'installation adapté à votre
système. **Rien n'est téléchargé et installé automatiquement par ce parcours.**
Faites une sauvegarde avant de remplacer l'application.

### Comprendre les contrôles d'URL

Le diagnostic local d'une URL signale par exemple HTTP, une syntaxe invalide ou
un domaine internationalisé. **HTTPS ne prouve pas qu'un site est digne de
confiance.**

Dans l'éditeur, ce diagnostic s'affiche sous le champ URL sous forme de pastille
: neutre pour une adresse HTTPS non vérifiée, orange pour un point d'attention
(HTTP, hôte interne, domaine internationalisé), rouge pour une URL à corriger.
Survolez une pastille pour lire le détail ; le bouton ⓘ regroupe les
explications. Le bouton **Vérifier** n'apparaît que pour une adresse HTTPS
publique ; une seconde pastille indique alors le résultat du contrôle en ligne,
avec son heure dans l'infobulle. Ce résultat reste affiché si vous revenez sur
le secret pendant la session, tant que l'hôte (protocole, domaine, port) ne
change pas ; il n'est jamais enregistré et disparaît au verrouillage ou à la
déconnexion. Sans URL, rien ne s'affiche.

Dans l'éditeur, un contrôle en ligne DNS/TLS est facultatif et demande votre
accord **pour chaque contrôle**. Le résolveur DNS et le serveur cible peuvent
observer le domaine et votre adresse IP. Le contrôle contacte l'hôte, pas la
page : il n'envoie ni chemin, ni paramètres, ni secret, ni cookie, ni
identifiant. Les adresses internes sont bloquées.

Un certificat TLS valide ne garantit ni la réputation du site, ni l'existence de
la page. Une erreur réseau ne prouve pas que le domaine est malveillant. Le
centre de sécurité n'effectue pas ces connexions.

Les liens externes et l'ouverture d'une URL constituent d'autres actions réseau
explicites. Les tâches locales sur vos secrets ne nécessitent pas d'activer les
contrôles d'URL ou de mises à jour. Les actions d'une carte n'ouvrent que les
URL HTTP(S) avec un hôte et sans identifiants intégrés. Tout autre lien est
refusé avant d'appeler le navigateur, de toucher au presse-papiers, au compteur
d'usage ou à l'audit. Une adresse comme `example.fr` est refusée : saisissez le
schéma complet, par exemple `https://example.fr`. Le diagnostic de l'éditeur
signale ce cas dès la saisie, sans bloquer l'enregistrement des anciennes
entrées.

## Dépanner

<!-- markdownlint-disable MD013 -->

| Problème | Vérifications et action |
| --- | --- |
| Connexion refusée | Vérifiez l'identifiant, la disposition du clavier et le mot de passe ; respectez un éventuel délai après échecs. Pour TOTP, vérifiez l'heure du téléphone et utilisez un code récent. |
| PIN refusé ou absent après redémarrage | Il est limité à la session en mémoire. Utilisez le mot de passe maître ; après trois erreurs ou expiration, configurez-le à nouveau une fois connecté. |
| Verrouillage trop rapide | Ajustez le délai dans le profil plutôt que de désactiver la protection. |
| Secret introuvable | Vérifiez coffre actif, portée de la recherche (Ce coffre ou Tous les coffres), recherche, filtres et corbeille. Un retrait de partage peut aussi supprimer votre accès. |
| Import partiellement réussi | Consultez le bilan, le format des sept colonnes et les droits du coffre cible. Ne réimportez que les lignes non créées. |
| Erreur de déchiffrement à l'import | Vérifiez le coffre choisi et votre accès à ses clés ; ce message n'indique pas nécessairement un CSV invalide. Ne réinitialisez pas la base pour le contourner. |
| Phrase refusée à la restauration | Utilisez la phrase associée à ce fichier, dans le bon ordre. Vérifiez aussi format, intégrité et limite mono-compte. La phrase seule ne suffit pas. |
| Mise à jour indisponible | Vérifiez la connexion et réessayez plus tard ; vos opérations locales restent disponibles. |

<!-- markdownlint-enable MD013 -->

Pour identifier l'installation, utilisez le dialogue **À propos**, ou les
commandes suivantes si le binaire est accessible dans votre terminal :

```sh
heelonvault --version
heelonvault --startup-check
```

`--version` affiche la version installée sans ouvrir la base ni l'interface.
`--startup-check` initialise les services et applique les migrations
habituelles, puis quitte sans ouvrir l'interface : **ce n'est pas un diagnostic
en lecture seule**. Utilisez-le avec la même installation et la bonne base ; il
n'existe pas ici de commande de restauration à substituer au parcours graphique.

Avant de transmettre un journal au support, retirez les informations sensibles.
Ne joignez jamais mot de passe maître, phrase de récupération, QR TOTP, clé
privée ou CSV contenant vos secrets.

### Pour aller plus loin

- [Installation et démarrage rapide](QUICKSTART.fr.md)
- [Architecture et modèle de données](ARCHITECTURE.md)
- [Guide de sécurité](../SECURITY.fr.md)
