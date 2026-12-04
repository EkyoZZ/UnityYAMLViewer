## Optimisation PNG par lot

`pngopt [-all] <file-or-directory> [...]`

Traite uniquement les fichiers directement dans le dossier et déduplique les chemins. Supprime iTXt sur place. Le canal alpha est retiré uniquement des PNG statiques RGBA 32 bits dont tous les pixels ont une valeur alpha de 255.

| Options | |
| --- | --- |
| `-all` | Inclure les sous-dossiers en ignorant les liens symboliques et les jonctions |
| `-h, --help` | Afficher l’aide |
| `--` | Traiter les arguments restants comme des chemins |

### Exemples PowerShell

```powershell
.\unity_yaml_viewer.exe pngopt "a.png" "b.png" "Assets\UI"
```

```powershell
.\unity_yaml_viewer.exe pngopt -all "Assets\UI"
```

État du résultat: `alpha`, `itxt`, `both`, `unchanged`, `failed`.

## Compactage 9-slice par lot

`slice9 <file-or-directory> [...] [options]`

Prend en charge PNG, TGA, BMP et WebP statique. Les résultats plus petits remplacent les originaux sans sauvegarde. Les fichiers .meta compatibles pour un Sprite unique peuvent être actualisés. Utilisez `--dry-run` pour vérifier le plan.

| Options | |
| --- | --- |
| `-r, --recursive` | Inclure les sous-dossiers |
| `--preview` | Ouvrir jusqu’à 10 aperçus modifiables sans écriture automatique |
| `--dry-run` | Calculer le plan sans écrire de fichier |
| `--center WxH` | Centre conservé pour l’étirement, 4x4 par défaut |
| `--repeat-count XxY` | Cycles conservés pour la répétition, 1x1 par défaut |
| `--direction auto / both / horizontal / vertical` | Choisir la direction du compactage |
| `--mode auto / stretch / repeat` | Choisir le mode de compactage |
| `--no-preserve-edges` | Autoriser le rognage des marges transparentes |
| `--no-align4` | Désactiver l’alignement sur les multiples de quatre |
| `--report FILE` | Enregistrer un rapport JSON dans un nouveau fichier |
| `-h, --help` | Afficher l’aide |
| `--` | Traiter les arguments restants comme des chemins |

### Exemples PowerShell

```powershell
.\unity_yaml_viewer.exe slice9 "Assets\UI" -r --dry-run
```

```powershell
.\unity_yaml_viewer.exe slice9 "a.png" "b.png" --preview
```

## Ouvrir des fichiers

Entourez de guillemets chaque chemin contenant des espaces ou des caractères spéciaux.

```powershell
.\unity_yaml_viewer.exe "a.png" "Project Assets\b.prefab"
```

## Résultats et codes de sortie

`pngopt` et `slice9` affichent du JSON avec les résultats par fichier. Le code 0 indique l’absence d’échec, 1 un échec de fichier et 2 une erreur d’argument ou de rapport. Dans PowerShell, `Start-Process -Wait -PassThru` permet d’attendre et de lire le code de sortie.

## Optimisation par lot des images clés des Clips

Remplace les originaux par défaut, sans sauvegarde. Accepte un fichier, plusieurs fichiers ou dossiers mélangés. --recursive inclut les sous-dossiers ; doublons et liens ignorés. --report-dir est facultatif et désigne un nouveau dossier de rapports ; par défaut, dossier horodaté dans le répertoire de travail. --output est son alias et ne produit plus de copies. --in-place est facultatif. Tolérance 0.001, valeur finie 0–1000, au maximum 64 MiB par entrée.

Utilise les optimisations .anim et FBX binaire existantes pour tous les Takes avec statistiques des Clips découpés. Courbes partagées ou non prises en charge conservées. Écrit et relit un fichier temporaire voisin, vérifie source et métadonnées puis remplace. Métadonnées et GUID inchangés ; aucune réduction, aucune réécriture. Continue après un échec individuel sans annuler les remplacements terminés.

report.json et report.csv avec BOM UTF-8 indiquent les clés avant/après, suppressions, erreurs, tailles et octets économisés (négatif : augmentation). Ne pas additionner les Clips superposés ni les métriques répétées du CSV. Tailles hors métadonnées. Codes : 0 succès, 1 erreurs avec rapports écrits, 2 erreur de paramètres/parcours/rapports. Sous PowerShell attendre avec Start-Process -Wait -PassThru. Détails : docs/command-line.md.

`clipopt <file-or-directory> [...] [--recursive] [--tolerance <number>] [--report-dir <new-directory>] [--export-dir <directory>]`

```powershell
.\unity_yaml_viewer.exe clipopt "Walk.anim"
```

```powershell
.\unity_yaml_viewer.exe clipopt "Walk.anim" "Hero.fbx" "Enemy.fbx"
```

```powershell
.\unity_yaml_viewer.exe clipopt "Assets\Animations" --recursive --tolerance 0.001 --report-dir "Reports\new-run"
```

--export-dir DIRECTORY écrit des copies et conserve sources et métadonnées. Incompatible avec --in-place. Le dossier peut exister ; les fichiers numérotés ne sont jamais écrasés. Le GUID des copies est omis pour régénération par Unity. --output désigne toujours les rapports uniquement.
