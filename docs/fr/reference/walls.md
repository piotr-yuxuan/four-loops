# Les cloisons entre les concepts

Chaque concept<sup>[📚](../lexicon.md#concept "concept")</sup> a un seul dossier et le dossier d’un concept n’importe jamais celui d’un autre. Telle est la règle des cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, que `four-loops check` applique aux importations des sources du projet en Rust (`.rs`), en Python (`.py`) et en Clojure (`.clj`, `.cljc`, `.cljs` et `.bb`).

```mermaid
flowchart TB
  syncs["synchronisations<br/>src/syncs/"]
  subgraph concepts["les concepts"]
    direction LR
    order["src/order/"] x--x|"jamais"| basket["src/basket/"]
  end
  shared["dossier partagé<br/>src/shared/"]
  syncs -->|"peuvent importer"| concepts
  syncs -->|"peuvent importer"| shared
  concepts -->|"peuvent importer"| shared
```

Ce qui se trouve ailleurs peut importer tout cela et en être importé, hormis ce que contient [la racine](#ce-qui-peut-importer-quoi) d’une crate ou d’un paquet, dont l’importation n’est permise, parmi les trois emplacements ci-dessus, qu’aux synchronisations<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>.

| Pour savoir | Lire |
|---|---|
| dans lequel de ces emplacements se trouve un fichier | [Où se trouve un fichier](#où-se-trouve-un-fichier) |
| si une importation est permise, en détail | [Ce qui peut importer quoi](#ce-qui-peut-importer-quoi) |
| quelles importations sont relevées et lesquelles ne le sont pas | [Ce qui est lu](#ce-qui-est-lu) |
| ce que dit une erreur ou une note de `check` | [Comment un franchissement est signalé](#comment-un-franchissement-est-signalé), [ce qui franchira une cloison](#ce-qui-franchira-une-cloison), [le code à côté de son dossier](#du-code-à-côté-de-son-dossier), [les comptes](#les-comptes) |
| comment un serveur applique les cloisons | [Les cloisons sur un serveur sans four-loops](#les-cloisons-sur-un-serveur-sans-four-loops), [ce qui n’est plus à jour](#ce-qui-nest-plus-à-jour) |

## Où se trouve un fichier

[Les réglages](settings.md) nomment le dossier des synchronisations et celui des valeurs partagées. Quand ils [n’en nomment aucun](settings.md#des-mots-sans-cloisons), le projet n’a pas de cloisons et rien de ce qui suit ne s’y applique. Le dossier d’un concept est celui qui contient un `CONCEPT.md`. Un fichier n’a qu’un emplacement, le premier de ceux-ci qui convienne :

1. Le plus proche des dossiers de concepts situés au-dessus de lui ;
2. Le dossier des synchronisations ;
3. Le dossier partagé ;
4. Ailleurs.

Ainsi, quand `src/groceries/` et `src/groceries/basket/` sont tous deux des dossiers de concepts, `src/groceries/basket/page.rs` se trouve dans *basket* (le panier) et une importation de l’un à l’autre franchit une cloison, dans quelque sens que ce soit. Autour d’un concept qui n’est que proposé, nulle cloison ne se dresse encore ; le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> [annonce celles qui viendront](#ce-qui-franchira-une-cloison).

En Clojure, un fichier appartient aussi au dossier de même nom placé à côté de lui : `src/groceries/order.clj` se trouve dans `src/groceries/order/`, puisque la place qu’occupe ce fichier est la seule d’où l’espace de noms `groceries.order` puisse être chargé. Il n’y a rien à déplacer. Il en va de même de `syncs.clj` et de `shared.clj`.

Un concept a un seul dossier. Quand son code en Clojure est réparti entre `src/clj/groceries/order/` et `src/cljs/groceries/order/`, les cloisons n’entourent que ce que contient le dossier où se trouve le `CONCEPT.md`. Placez les `.clj`, les `.cljc` et les `.cljs` côte à côte, dans un même dossier de sources.

## Ce qui peut importer quoi

| Un fichier situé dans | un autre concept | les synchronisations | le dossier partagé | ailleurs | ce que contient la racine |
|---|---|---|---|---|---|
| le dossier d’un concept | franchit une cloison | franchit une cloison | permis | permis | franchit une cloison |
| le dossier partagé | franchit une cloison | franchit une cloison | permis | permis | franchit une cloison |
| les synchronisations | permis | permis | permis | permis | permis |
| ailleurs, par exemple `main.rs` | permis | permis | permis | permis | permis |

**La racine** est le `lib.rs` ou le `main.rs` d’une crate, ou le `__init__.py` du paquet de plus haut niveau. Ce qu’elle contient elle-même, qu’elle le définisse ou le réexporte, s’atteint par `crate::Payment` ou `from groceries import Payment`. La racine prise tout entière compte aussi, puisqu’elle donne accès à tout le reste : `use crate::*`, `use crate as root`, `extern crate self as root`, `import groceries`, `from groceries import *`.

En Clojure, il n’y a pas de racine, car chaque espace de noms s’atteint par son nom entier : `src/groceries.clj` et `src/groceries/core.clj` se trouvent ailleurs, comme `src/cli.rs`.

Le code des tests compte comme tout autre.

## Ce qui est lu

**En Rust** : les chemins qui commencent par `crate`, `self` ou `super`, dans les arbres de `use`, dans les types et les expressions et parmi les lexèmes d’une macro, `$crate` compris ; et `extern crate self as <name>`.

- La racine de la crate est dans le plus proche des dossiers situés au-dessus du fichier qui contienne un `lib.rs` ou un `main.rs`. Un fichier qui n’en a aucun au-dessus de lui n’appartient à aucune crate et passe pour ne rien importer.
- On suit un chemin de fichier en fichier, `name.rs` ou `name/mod.rs`, aussi loin que mènent ses noms. Il mène au dernier fichier trouvé : `crate::order::session::Session` à `src/order/session.rs`. Un chemin qui ne mène à aucun fichier désigne ce que contient la racine.
- Un module écrit dans le fichier avec son corps, par exemple `mod tests { ... }`, est un échelon de plus pour `super`, y compris parmi les lexèmes d’une macro.
- Chaque nom qu’introduit un arbre de `use` est une importation, à la ligne où ce nom commence.

**En Python** : `import` et `from ... import`, où qu’ils se trouvent, y compris les importations relatives et celles qui sont sous `TYPE_CHECKING`.

- On cherche les importations absolues à partir du plus proche `src/` situé au-dessus du fichier et dépourvu d’`__init__.py` ; quand il n’y en a pas, à partir du dossier situé au-dessus du paquet de plus haut niveau où se trouve le fichier. Celle dont le premier nom ne s’y trouve pas se cherche à partir de la racine du projet, comme dans `from src.groceries.order import Payment` ; celle dont le premier nom n’y est pas non plus appartient à une autre bibliothèque et est laissée de côté.
- Un module mène à son `__init__.py`, à défaut à son fichier, à défaut à son dossier, qui peut se passer d’un `__init__.py` quand il contient des sources en Python, ou en Rust, dont on compile un module.
- Ce qui vient après `import`, ou entre `from` et `import`, est un module. Celui que git ne voit pas, par exemple un `_version.py` engendré ou un `.so` compilé, se trouve là où l’indique son chemin. Un nom placé après `from groceries import` et qui n’est pas un module vu de git est un nom que contient `groceries`.

**En Clojure** : tout nom qui mène à un espace de noms du projet, où qu’il se trouve dans le fichier.

- Un espace de noms se reconnaît au `ns` placé au premier niveau des sources que git voit dans le projet, quel que soit le dossier de sources où elles se trouvent. `-` et `_` ne font qu’un. Quand plusieurs fichiers déclarent le même, on retient celui qui a le plus de dossiers de tête en commun avec le fichier qui importe, puis le premier dans l’ordre des chemins. Un espace de noms qu’aucun fichier ne déclare appartient à une autre bibliothèque et est laissé de côté.
- Ce que nomment `:require`, `:use`, `:require-macros` et `:use-macros` dans `ns`, ainsi que `(require '...)` et `(use '...)`, est un espace de noms, même avec `:as-alias`. Après un préfixe, `[groceries [order :as order] basket]`, chaque nom est une importation.
- Partout ailleurs, un symbole qui contient un point compte : `groceries.order/pay` sans `require`, `#'groceries.order/pay`, un symbole cité ou un symbole placé dans le corps d’une macro. Ce qui précède la barre oblique est l’espace de noms.
- Compte aussi un mot-clé écrit avec le nom entier d’un espace de noms qui contient un point, `:groceries.order/paid`, de même qu’une table `#:groceries.order{...}` et qu’un nom dans `:keys`. `::order/paid` s’écrit avec un alias, dont on lit le `require`.
- Est une classe tout nom dont la dernière partie commence par une majuscule, `groceries.order.Payment`, `groceries.order.Payment.` ou `groceries.order.Payment/create`, ainsi que chacun de ceux que nomme `(:import (groceries.order Payment Order))` ou `(import ...)`. Elle mène à la source en Java dont le chemin s’achève par son nom, si git en voit une, sinon à l’espace de noms qui précède sa dernière partie. Ce qui suit un `$` est laissé de côté.
- Toute branche d’une conditionnelle de lecture est lue, comme si elle occupait la place de la conditionnelle.

Ce qui se trouve dans `(comment ...)` ou après `#_` n’est pas une importation. Une méthode du projet nommée `comment` ou `import` est du code, qui est lu : `(comment [this text] ...)`, à l’intérieur d’une autre forme, est tenu pour une méthode, pourvu qu’aucun nom du vecteur ne contienne de point. Il en va de même des arguments d’une fonction nommée `import`.

**Ne sont pas lus**, quel que soit le langage :

- Un nom qu’un autre fichier réexporte : une importation est jugée d’après l’endroit où elle mène d’abord ;
- Les importations faites pendant l’exécution du programme (`importlib`), ou au moyen d’un texte (`include!`, `#[path = "..."]`) ;
- Un chemin qui commence par un nom déjà présent dans la portée, par exemple celui d’un module enfant, `basket::Basket` ;
- En Python, un attribut atteint par un module déjà importé, `groceries.order.Payment` après `import groceries.basket` ;
- Les crates et les paquets distincts : les cloisons ignorent tout d’un projet où chaque concept a sa propre crate ;
- En Clojure, un nom qu’un espace de noms réexporte, `(def pay order/pay)`, un fichier chargé par son chemin, `(load "order/session")`, et un nom construit à partir d’un texte, `(symbol "groceries.order" "pay")` ;
- En Clojure, un mot-clé ou un symbole dont l’espace de noms n’a qu’un mot, `:order/paid` ou `order/pay` : rien ne le distingue d’un alias ni d’une simple clé ;
- En Clojure, les arguments d’une fonction du projet nommée `comment` ;
- En Clojure, un espace de noms que git ne voit pas, par exemple engendré, et une classe à laquelle `gen-class` donne un autre nom que celui de son espace de noms ;
- Les importations d’une source en Java, un module de JavaScript requis par une chaîne et les fichiers d’EDN.

D’un fichier dont la syntaxe est fautive, on lit ce qui peut l’être. Un chemin placé dans un commentaire ou dans une chaîne n’est pas une importation ; `pub(in crate::order)`, qui n’importe rien, n’en est pas une non plus.

## Comment un franchissement est signalé

Une seule ligne réunit toutes les importations qui mènent d’un emplacement à un autre à travers une cloison et dit où pareille chose devrait se trouver :

```text
src/basket/checkout.rs:3: `crate::order::Payment` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

Quand plusieurs importations ont même départ et même arrivée, la ligne en donne le nombre, puis les énumère ; celle qui se trouve deux fois sur une ligne d’un fichier n’est nommée qu’une fois. Le fichier et la ligne précèdent une importation quand ils ne sont pas ceux de la précédente ; la ligne seule, `:7`, quand le fichier est le même :

```text
src/basket/checkout.rs:3: 3 imports cross the wall between basket and order: `crate::order::Payment`, :7 `crate::order::Order`, src/basket/told.rs:2 `crate::order::Payment`.
```

Les lignes qui appellent un même conseil sur la place de la chose se suivent et seule la première le donne : pour une ligne qui n’en a pas, comme celle-ci, vaut celui de la ligne la plus proche au-dessus d’elle qui en ait un. Pour le reste, les lignes viennent dans l’ordre de leur première importation. Le conseil dépend de l’endroit où mène l’importation :

| L’importation mène | Où la chose a sa place |
|---|---|
| d’un concept à un autre | une réaction, dans les synchronisations ; un nom ou une valeur dépourvue de sens, dans le dossier partagé ; une valeur qui a un sens, là où elle est, une synchronisation se chargeant de la remettre |
| aux synchronisations | ce qui prend part à une réaction, dans les synchronisations, qui remettent au concept ce dont il a besoin |
| du dossier partagé à un concept | ce qui a besoin du sens du concept, dans le dossier du concept, ou dans les synchronisations si c’est une réaction |
| à ce que contient la racine | là où elle se trouve, quand la racine ne fait que la réexporter (les cloisons y valent aussi) ; sinon dans le concept dont elle a le sens, dans le dossier partagé si elle n’en a aucun, dans les synchronisations si c’est une réaction |

## Ce qui franchira une cloison

Un dossier qui contient un `CONCEPT.proposed.md`, mais pas de `CONCEPT.md`, devient celui d’un concept dès que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> accepte<sup>[📚](../lexicon.md#accepter "accept")</sup> ce concept. Une importation qui ne franchit rien aujourd’hui, mais franchira alors une cloison, donne lieu à une note et ne fait rien échouer. La note nomme le concept à accepter, ou dit `both` (les deux) quand aucun des deux ne l’est encore :

```text
src/refund/mod.rs:3: `crate::delivery::Deliveries` will cross the wall between refund and delivery once the owner accepts both. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
```

Le reste de la note est le même que pour un franchissement, une seule ligne réunissant là aussi plusieurs importations ; le conseil n’est donné qu’une fois pour les notes, comme pour les erreurs. C’est le moment de déplacer le code, avant l’acceptation, qui sans cela ferait échouer le contrôle.

## Du code à côté de son dossier

Ce cas ne se présente qu’en Rust et en Python : en Clojure, le fichier voisin [se trouve déjà dans le dossier](#où-se-trouve-un-fichier).

Dans un projet qui existe déjà, le code d’un concept se trouve souvent, au début, à côté de son dossier : `src/order.rs` à côté de `src/order/`, qui contient le `CONCEPT.md`. Un tel fichier se trouve « ailleurs » jusqu’à ce que son propriétaire le déplace. Rien de ce qu’il importe ne franchit de cloison, non plus qu’une importation qui mène à lui, et il donne lieu à une seule note :

```text
src/order.rs: the code of order is not in its folder yet: 3 of its imports will cross a wall once it is src/order/mod.rs
```

Ce nombre est établi comme si le code de chaque concept se trouvait déjà dans son dossier. En Python, `order.py` à côté de `order/` relève du même cas tant qu’`order/` ne contient pas d’`__init__.py` : Python lui-même charge alors `order.py`. Un `syncs.rs` ou un `shared.rs` à côté de son dossier donne lieu à la même note.

Le code placé à côté du dossier d’un concept qui n’est que proposé ne donne encore lieu à aucune note. Celle-ci vient avec l’acceptation du propriétaire, qui ne fait rien échouer, puisque ce code se trouve toujours ailleurs.

Un projet dont tous les fichiers sont au même niveau reçoit ainsi ses cloisons un concept après l’autre.

## Les comptes

```text
14 files and 31 imports read, 2 files in no concept's folder: src/cli.rs, src/main.rs
```

Les fichiers sont les sources en Rust, en Python et en Clojure que git voit dans les dossiers des réglages, `concepts`, `syncs` et `shared`, ou [à côté de l’un d’eux](#du-code-à-côté-de-son-dossier), tel `src/syncs.rs`. Les importations sont celles qui mènent à l’intérieur du projet. Le dernier nombre est celui des fichiers qui se trouvent ailleurs : ni dans le dossier d’un concept, ni dans celui des synchronisations, ni dans le dossier partagé. La ligne en nomme trois au plus ; s’il y en a davantage, c’est que du code attend d’être déplacé et elle n’en donne que le nombre.

## Les cloisons sur un serveur sans four-loops

`check` applique les cloisons à lui seul. Pour un serveur où four-loops n’est pas installé, `four-loops page` les écrit aussi sous forme de contrats d’import-linter, pour un projet en Python, dans `.four-loops/walls/import-linter.ini`. La première ligne de ce fichier donne la commande, à lancer depuis la racine du projet : `lint-imports .four-loops/walls/import-linter.ini`, précédée de `PYTHONPATH=src` quand les paquets se trouvent dans `src/`.

Dès qu’il existe un concept, le fichier est écrit s’il doit contenir un contrat, c’est-à-dire quand le dossier d’un concept, ou le dossier partagé, contient un `__init__.py`. Dans les autres cas, rien n’est écrit et le fichier, s’il existe déjà, demeure.

import-linter en voit moins que `check`, qui seul fait foi. Il ne voit ni un dossier sans `__init__.py` ni une importation que l’on ne trouve qu’à partir de la racine du projet, `src.groceries.order`, et il refuse un contrat entre un concept et celui dont le dossier se trouve dans le sien. Rien n’y interdit non plus d’importer un concept dont le code se trouve encore à côté de son dossier.

## Ce qui n’est plus à jour

`four-loops check` compare ce fichier à ce que `four-loops page` écrirait ; toute différence donne lieu à une note, qui ne fait rien échouer. `four-loops page` récrit le fichier, de même que chaque acceptation, mais jamais à travers un lien, que la note nomme alors. Jusque-là, le serveur juge d’après les anciennes cloisons ou, dès qu’un paquet a changé de nom, échoue sans un mot de four-loops.

<!-- translates ef876bc851312c081accdbe72263290f9e270fa2 -->
