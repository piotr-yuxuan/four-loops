# Accélérer Alloy

Au terme de ce guide, `four-loops check` prendra moins de temps quand il demande à Alloy d’éprouver vos assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>. Suivez ce guide si le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> est lent après le changement d’une assertion ou s’il dit `undecided: a command passed its deadline` (indécis : une commande a dépassé son délai). Quand les assertions n’ont pas changé, le contrôle lit le cache et rien de tout cela n’est nécessaire.

Il vous faut un projet où `four-loops check` puisse s’exécuter, ainsi qu’[Alloy et un JDK](install-four-loops.md#lui-donner-alloy-si-vous-énoncez-des-assertions). Pour construire le solveur<sup>[📚](../lexicon.md#solveur "solver")</sup>, il faut un clone de four-loops, Linux, nix et un accès au réseau.

## Mesurer où vous en êtes

Faites travailler Alloy de nouveau, sans passer par le cache :

```console
$ four-loops check --fresh
...
claims: ... checks passed in ... ms, minisat with the jar's natives, ...
...
```

Avec `--fresh`, la ligne `claims:` nomme le solveur qui a servi et donne le temps qu’a pris Alloy, en millisecondes. Commencez par le solveur, puis voyez ce qui est lent dans vos propres assertions :

```mermaid
flowchart TD
  S{"Quel solveur a servi ?"}
  S -->|"minisat with the jar's natives"| B["Construire celui qui est optimisé"]
  S -->|"sat4j"| L["Le solveur natif ne s’est pas chargé : l’aider à trouver ses bibliothèques"]
  S -->|"minisat with optimised natives"| W{"Où passe le temps ?"}
  W -->|"une commande que contiennent les assertions"| O["Réduire sa propre étendue"]
  W -->|"une vérification dérivée, essayée deux fois"| C["Abaisser confirm_scope"]
  W -->|"une commande qui dépasse son délai"| T["Allonger le délai"]
```

[Pourquoi Alloy est lent, ou rapide](../why/why-alloy-is-slow-or-fast.md) donne les temps des assertions d’un même projet avec chaque solveur.

## Construire le solveur natif optimisé

Le MiniSat du jar est compilé sans optimisation. La construction vous donne le même, optimisé.

1. Dans un clone de four-loops, construisez-le une fois :

   ```console
   $ make natives
   ...
   built: /home/me/.cache/four-loops/natives/ab4da58694ef9306
   ```

   Une seconde exécution affiche `up to date` (à jour) et ne construit rien.

2. Dans le même clone, liez-le à côté du `four-loops` installé, qui le trouve dès lors, quel que soit le dossier de votre machine où vous travaillez, sans aucune variable à définir :

   ```console
   $ make install
   ...
   linked: /home/me/.local/share/four-loops
   checked without a development shell: claims: 14 of 14 checks passed in 427 ms, minisat with optimised natives, ...
   ```

   Dans le clone même, entrez de nouveau dans `nix develop` : il donne à `FOUR_LOOPS_ALLOY_NATIVE` le dossier du solveur et, si celui qui répond aux sources de ce clone n’est pas construit, vous en avertit en une ligne.

3. Vérifiez qu’il se charge : lancez de nouveau `four-loops check --fresh`. La ligne `claims:` porte `minisat with optimised natives`, c’est-à-dire minisat avec les bibliothèques natives optimisées, et son temps diminue.

Le solveur fait partie de la clé du cache : le premier contrôle qui suit un changement de solveur fait donc travailler Alloy.

<details><summary>La ligne dit toujours <code>sat4j</code></summary>

Le solveur natif ne s’est pas chargé et Alloy s’est rabattu sur SAT4J, son solveur écrit en Java. Le solveur natif est lié à la glibc et à la `libstdc++` du nixpkgs que fixe four-loops : avec un autre JDK, tel que Temurin sous NixOS, donnez à `LD_LIBRARY_PATH` le dossier de cette `libstdc++` ([environnement](../reference/environment.md)). Si [les réglages](../reference/settings.md) contiennent `solver = "sat4j"`, c’est SAT4J même qu’ils demandent : ôtez cette ligne.

</details>

<details><summary>Le construire dans un autre dossier ou s’en servir hors de four-loops</summary>

`make natives` construit dans votre cache, dans le dossier qui répond à ses sources : tous les clones et tous les arbres de travail de four-loops qui ont les mêmes sources le partagent et `scripts/build-native-solvers.sh --where` le nomme. Si vous modifiez le script, il construit dans un dossier distinct.

Pour le construire ailleurs, par exemple sur une machine d’intégration continue, nommez le dossier : `scripts/build-native-solvers.sh <folder>`, puis donnez vous-même ce dossier à `FOUR_LOOPS_ALLOY_NATIVE`.

Un Alloy lancé hors de four-loops, par exemple par `alloy6 exec`, le charge quand sa JVM reçoit `-Dalloy.native.lib.minisat=<folder>/libminisat.so` ; si ce fichier n’existe pas, il se rabat sans erreur sur la copie du jar.

</details>

## Choisir scope et confirm_scope

Réglez l’un et l’autre dans la table `[claims]` du [`four-loops.toml`](../reference/settings.md) du projet :

```toml
[claims]
scope = 3
confirm_scope = 5
```

- **C’est surtout de `scope`, l’étendue<sup>[📚](../lexicon.md#étendue "scope")</sup>, que dépend le coût de chaque vérification<sup>[📚](../lexicon.md#vérification "check")</sup> dérivée** : c’est le nombre d’atomes par signature. Gardez la valeur par défaut, 3, à moins que les assertions d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> n’aient besoin de plus d’atomes pour montrer ce qu’elles disent.
- **`confirm_scope` ne prend de temps que lorsqu’une vérification dérivée est sur le point d’échouer** : celle qui échoue à `scope` s’exécute de nouveau à `confirm_scope` et n’est tenue pour un échec que si elle échoue là encore. L’abaisser, sans descendre au-dessous de `scope`, épargne ce temps, au risque d’un échec que démentirait une étendue plus grande.

Après un changement de réglages, le cache ne sert pas : le contrôle suivant fait travailler Alloy.

## Allonger le délai des assertions lourdes

Accordez à chaque commande plus que les 60 secondes par défaut :

```toml
[claims]
timeout = 180
```

Au-delà de `timeout`, une commande reste indécise : `check` se termine avec le code 3, à moins qu’il n’ait aussi trouvé une erreur, et ne conserve pas les verdicts sur ce fichier. Les commandes `check` propres aux assertions, qui doivent épuiser leur étendue pour réussir, sont les plus exposées à manquer de temps sur une machine lente ou chargée, telle qu’une machine partagée d’intégration continue.

## Réduire l’étendue propre à une assertion

Donnez à chaque commande la plus petite étendue qui éprouve encore ce qu’elle énonce et n’en donnez une plus grande qu’aux signatures qui en ont besoin. Le `scope` des réglages ne s’applique pas aux commandes que contiennent les assertions : chacune s’exécute à l’étendue qu’elle indique, comme le fait `check Placed for 4`.

```alloy
check Placed for 3 but 5 Book
```

Plus l’étendue est petite, moins Alloy essaie de cas, de sorte qu’une assertion éprouvée à 3 en dit moins qu’une assertion éprouvée à 4.

## Voir aussi

- [Les assertions d’un concept](../reference/claims.md) : ce que demande chaque vérification.
- [Pourquoi Alloy est lent, ou rapide](../why/why-alloy-is-slow-or-fast.md) : pourquoi Alloy 6.2 est lent tel qu’il est livré et comment four-loops y remédie.

<!-- translates fad214149133034c013cded9f172c67350253614 -->
