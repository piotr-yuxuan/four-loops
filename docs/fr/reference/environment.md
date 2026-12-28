# Environnement

four-loops lit les variables que voici. Dans ce dépôt, `nix develop` donne leur valeur aux deux premières, ainsi qu’à `FOUR_LOOPS_ALLOY_NATIVE` une fois que `make natives` a construit le solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> pour ses sources. Hors de ce shell, aucune n’est nécessaire là où Alloy se trouve [à côté du binaire](#où-four-loops-cherche-alloy), qu’on l’y ait mis en suivant le guide d’installation ou que `make install` l’y ait lié.

| Variable | Nécessaire à | Sens |
|---|---|---|
| `FOUR_LOOPS_ALLOY_JAR` | `check`, `accept` et `question ask --claim`, là où il y a des [assertions](claims.md) | Le jar d’Alloy 6.2, tel que `.../share/alloy/alloy6.jar` du paquet `alloy6` de nixpkgs. |
| `JAVA_HOME` | ces trois mêmes commandes | Un JDK 17 ou ultérieur : four-loops compile son lanceur avec le `javac` de ce JDK. |
| `LD_LIBRARY_PATH` | les solveurs natifs, avec certains JDK | Les solveurs JNI d’Alloy sont liés à `libstdc++`. Le JDK 21 de nixpkgs la trouve de lui-même ; d’autres, tel Temurin sur NixOS, veulent que son dossier soit nommé ici. |
| `FOUR_LOOPS_ALLOY_NATIVE` | une résolution plus rapide | Un dossier qui contient une `libminisat.so` construite avec optimisation, telle que la produit `scripts/build-native-solvers.sh`. Quand elle existe, elle remplace celle du jar, qui est compilée sans optimisation. Dans le dépôt de four-loops, `make natives` la construit dans le cache de l’utilisateur, au dossier de ses sources, `~/.cache/four-loops/natives/<key>`, et `nix develop` donne ce dossier pour valeur à cette variable ([accélérer Alloy](../how-to/speed-up-alloy.md)). |
| `FOUR_LOOPS_CACHE` | ces trois mêmes commandes | Le dossier du lanceur compilé et des verdicts sur les assertions, que partagent tous les projets et tous les arbres de travail. À défaut de cette variable, `four-loops/` dans `XDG_CACHE_HOME` ou, à défaut encore, dans `~/.cache/`. |
| `XDG_DATA_HOME` | ces trois mêmes commandes | Le dossier de données de l’utilisateur, qui contient les liens ci-dessous. Ce qui ne s’y trouve pas, four-loops le cherche dans `~/.local/share/`. |
| `CLAUDE_CODE_SESSION_ID` | toute commande, hormis `hook`, qui ajoute une ligne au [journal](journal.md#une-ligne) ; Claude Code indique la session à `hook`, qui lit cette variable quand cette indication lui manque | La session de Claude Code que nomme la ligne. Claude Code définit cette variable dans son shell. |

`XDG_DATA_HOME` et `XDG_CACHE_HOME` ne comptent que si leur valeur est un chemin absolu. Une variable vide équivaut à une variable absente.

## Où four-loops cherche Alloy

four-loops cherche séparément chacune des trois choses, dans cet ordre :

1. Ce que nomme sa variable ;
2. Le fichier ou le lien que le [guide d’installation](../how-to/install-four-loops.md) ou `make install` a mis dans `four-loops/`, au sein du dossier que nomme `XDG_DATA_HOME` ;
3. Quand ce dossier ne contient pas ce lien, ou en contient un qui ne mène nulle part, le lien de `~/.local/share/four-loops/`. four-loops trouve ainsi Alloy dans un projet dont le shell propre donne pour valeur à `XDG_DATA_HOME` un dossier du projet, alors que `make install` a placé ses liens dans le dossier personnel.

| Quoi | Variable | Lien |
|---|---|---|
| le jar d’Alloy | `FOUR_LOOPS_ALLOY_JAR` | `alloy`, dont `share/alloy/alloy6.jar` est le jar |
| le JDK | `JAVA_HOME` | `jdk` |
| le solveur optimisé | `FOUR_LOOPS_ALLOY_NATIVE` | `natives` ; à défaut de l’un et de l’autre, c’est celui du jar qui s’exécute, plus lentement |

four-loops ne prend jamais `java` dans le `PATH` : les solveurs ont besoin d’un JDK qui puisse les charger. four-loops signale une variable qui nomme une chose absente et n’essaie pas le lien à sa place. Les verdicts conservés dans le cache sont ceux du jar et du solveur auxquels mènent les liens, de sorte qu’après un nouveau `make install`, on ne reçoit jamais les verdicts d’un autre Alloy.

Faute d’un Alloy à interroger, les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> n’ont pas de verdict et `check` dit `undecided` ([codes de sortie](commands.md#codes-de-sortie)) ; il en va de même quand `FOUR_LOOPS_ALLOY_NATIVE` ne nomme aucun dossier, quand le jar n’est pas celui d’Alloy 6.2 et quand le JDK est antérieur à 17. La raison n’est donnée qu’une fois, quel que soit le nombre de concepts<sup>[📚](../lexicon.md#concept "concept")</sup>. Elle nomme la variable et chaque dossier où l’on a cherché ou, quand le lanceur ne se compile pas, le JDK et le jar tous deux, avec la première erreur de `javac` :

```text
FOUR_LOOPS_ALLOY_JAR does not name the Alloy 6.2 jar, and `make install` of four-loops has linked none in /home/me/groceries/.data/four-loops or in /home/me/.local/share/four-loops
/opt/jdk-11/bin/javac cannot compile the runner against /opt/alloy6.jar; four-loops needs a JDK 17 or later and the jar of Alloy 6.2: release version 17 not supported
```

Les notices<sup>[📚](../lexicon.md#notice "entry")</sup> n’en sont pas moins contrôlées et un projet sans assertions n’a besoin de rien de tout cela.

Quand le solveur natif ne se charge pas, faute de `LD_LIBRARY_PATH` par exemple, SAT4J s’exécute à sa place et une note en avertit. Ses verdicts ne sont pas conservés, afin que le solveur natif s’exécute dès qu’il peut se charger : jusque-là, chaque contrôle des assertions interroge Alloy de nouveau. Avec `solver = "sat4j"` dans [les réglages](settings.md), c’est SAT4J même que l’on demande. Ses verdicts sont alors conservés, sans aucune note.

Le dossier personnel d’Alloy, ses fichiers temporaires et le rapport que laisse Java quand il s’arrête brutalement vont dans un dossier `runner-...`, que chaque contrôle crée sous le cache et supprime en se terminant. Un contrôle interrompu de force laisse ce dossier derrière lui : on peut le supprimer.

<!-- translates 2006439e0cc039f3fd0b9c7c22dd1230f983606a -->
