# Environnement

four-loops lit les variables que voici. Dans ce dépôt, `nix develop` donne leur valeur aux deux premières, ainsi qu’à `FOUR_LOOPS_ALLOY_NATIVE` une fois que `make natives` a construit le solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> pour ses sources. Hors de ce shell, aucune n’est nécessaire là où Alloy se trouve [à côté du binaire](#où-alloy-est-cherché), qu’il y ait été mis selon le guide d’installation ou lié par `make install`.

| Variable | Nécessaire à | Sens |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`, `accept` et `question ask --claim`, là où il y a des [assertions](claims.md) | Le jar d’Alloy 6.2, tel que `.../share/alloy/alloy6.jar` du paquet `alloy6` de nixpkgs. |
| `JAVA_HOME` | les trois mêmes | Un JDK 17 ou ultérieur : four-loops compile son lanceur avec le `javac` de ce JDK. |
| `LD_LIBRARY_PATH` | les solveurs natifs, avec certains JDK | Les solveurs JNI d’Alloy sont liés à `libstdc++`. Le JDK 21 de nixpkgs la trouve de lui-même ; d’autres, tel Temurin sur NixOS, ont besoin de son dossier ici. |
| `FOUR_LOOPS_ALLOY_NATIVE` | une résolution plus rapide | Un dossier qui contient une `libminisat.so` construite avec optimisation, comme la construit `scripts/build-native-solvers.sh`. Là où elle existe, elle remplace celle du jar, qui est compilée sans optimisation. Dans le dépôt de four-loops, `make natives` la construit dans le dossier de ses sources au sein du cache de l’utilisateur, `~/.cache/four-loops/natives/<key>`, et `nix develop` donne ce dossier pour valeur à cette variable ([accélérer Alloy](../how-to/speed-up-alloy.md)). |
| `FOUR_LOOPS_CACHE` | les trois mêmes | Le dossier du lanceur compilé et des verdicts sur les assertions, que partagent tous les projets et tous les arbres de travail. Sans elle, `four-loops/` dans `XDG_CACHE_HOME`, ou sinon dans `~/.cache/`. |
| `XDG_DATA_HOME` | les trois mêmes | Le dossier de données de l’utilisateur, qui contient les liens ci-dessous. Ce qu’il ne contient pas est cherché dans `~/.local/share/`. |
| `CLAUDE_CODE_SESSION_ID` | toute commande, hormis `hook`, qui ajoute une ligne au [journal](journal.md#une-ligne) ; Claude Code dit la session à `hook`, qui lit cette variable là où elle ne lui est pas dite | La session de Claude Code que nomme la ligne. Claude Code la fixe dans son shell. |

`XDG_DATA_HOME` et `XDG_CACHE_HOME` ne comptent que lorsqu’elles sont des chemins absolus. Une variable vide compte pour une variable absente.

## Où Alloy est cherché

Chacune des trois choses est cherchée séparément, dans cet ordre :

1. Ce que nomme sa variable ;
2. Le fichier ou le lien que le [guide d’installation](../how-to/install-four-loops.md) ou `make install` a mis dans `four-loops/`, au sein du dossier que nomme `XDG_DATA_HOME` ;
3. Là où ce dossier ne contient pas un tel lien, ou en contient un qui ne mène nulle part, le lien de `~/.local/share/four-loops/`. Ainsi Alloy est trouvé dans un projet dont le shell propre donne pour valeur à `XDG_DATA_HOME` un dossier du projet, alors que `make install` a fait ses liens dans le dossier personnel.

| Quoi | Variable | Lien |
|---|---|---|
| le jar d’Alloy | `FOUR_LOOPS_ALLOY_JAR` | `alloy`, dont `share/alloy/alloy6.jar` est le jar |
| le JDK | `JAVA_HOME` | `jdk` |
| le solveur optimisé | `FOUR_LOOPS_ALLOY_NATIVE` | `natives` ; à défaut de l’une et de l’autre, celui du jar s’exécute, plus lentement |

`java` n’est jamais pris dans le `PATH` : les solveurs ont besoin d’un JDK qui puisse les charger. Une variable qui nomme une chose absente est signalée et son lien n’est pas essayé à sa place. Les verdicts gardés dans le cache sont ceux du jar et du solveur auxquels mènent les liens, de sorte qu’un nouveau `make install` ne répond jamais avec les verdicts d’un autre Alloy.

Sans un Alloy à interroger, les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> n’ont pas de verdict et `check` dit `undecided` ([codes de sortie](commands.md#codes-de-sortie)) ; une `FOUR_LOOPS_ALLOY_NATIVE` qui ne nomme aucun dossier compte pour cela, de même qu’un jar qui n’est pas celui d’Alloy 6.2 et qu’un JDK antérieur à 17. La raison est dite une fois, quel que soit le nombre de concepts<sup>[📚](../lexicon.md#concept "concept")</sup>. Elle nomme la variable et chaque dossier où l’on a cherché ou, quand le lanceur ne se compile pas, à la fois le JDK et le jar, avec la première erreur de `javac` :

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

Les notices<sup>[📚](../lexicon.md#notice "entry")</sup> sont contrôlées malgré tout et un projet sans assertions n’a besoin de rien de cela.

Là où le solveur natif ne se charge pas, faute de `LD_LIBRARY_PATH` par exemple, SAT4J s’exécute à sa place et une note le dit. Ses verdicts ne sont pas gardés, afin que le solveur s’exécute dès qu’il peut se charger : jusque-là, chaque contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> des assertions interroge Alloy de nouveau. `solver = "sat4j"` dans [les réglages](settings.md) demande SAT4J même, dont les verdicts sont gardés, et il n’y a pas de note.

Le dossier personnel d’Alloy, ses fichiers temporaires et le rapport d’un Java qui s’effondre vont dans un dossier `runner-...` que chaque contrôle crée sous le cache et retire à sa fin. Un contrôle tué le laisse là : il peut être supprimé.

<!-- translates 2006439e0cc039f3fd0b9c7c22dd1230f983606a -->
