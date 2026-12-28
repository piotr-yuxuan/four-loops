# Ranger du code existant sous ses concepts, un à la fois

Au terme de ce guide, le code de chaque concept<sup>[📚](../lexicon.md#concept "concept")</sup> se trouvera dans son dossier, derrière ses cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, et le programme aura fonctionné après chaque commit. Suivez ce guide si votre projet avait du code avant d’avoir des concepts.

Deux conditions sont d’abord à remplir :

- **Les notices<sup>[📚](../lexicon.md#notice "entry")</sup> sont là et vous les avez acceptées**<sup>[📚](../lexicon.md#accepter "accept")</sup> : [trouvez les concepts du projet](find-a-projects-concepts.md) ;
- **Les dossiers des concepts se trouvent là où les règles de votre projet les admettent.** S’il garde ses idées dans un dossier, ses cas d’utilisation dans un autre et ses fichiers ou sa base de données dans un troisième, commencez par [Dans un projet découpé en strates](in-a-project-cut-into-layers.md).

L’exemple est une petite crate en Rust, `groceries`, faite de trois fichiers de même niveau. On y a trouvé deux concepts : *Basket*, le panier, contient ce que quelqu’un va acheter ; *Order*, la commande, fixe ce qu’il a acheté et par quoi il l’a payé. Les dossiers contiennent leurs notices et le code se trouve encore à côté d’eux :

```text
src/main.rs
src/basket.rs
src/basket/CONCEPT.md
src/order.rs
src/order/CONCEPT.md
```

C’est un état fort convenable. Rust lit `src/order.rs` comme il l’a toujours fait et rien ne franchit encore de cloison, puisque aucun code ne se trouve derrière. En Python, la marche est la même et [une section, vers la fin](#en-python), dit ce qui diffère. En Clojure, rien n’est à déplacer et [les cloisons valent aussitôt](#en-clojure).

Vous prenez un fichier à la fois et vous vous arrêtez quand il vous plaît :

```mermaid
flowchart TD
  N["Le contrôle donne une note pour chaque fichier qui attend"] --> S["Prenez le fichier au plus petit nombre"]
  S --> H{"Combien d’importations franchiront une cloison ?"}
  H -->|"aucune"| M["Déplacez-le"]
  H -->|"une ou deux"| B["Déplacez-le et réparez-les dans le même commit"]
  H -->|"davantage"| F["Réparez-les d’abord, puis déplacez-le"]
  M --> C["Contrôlez, testez, validez"]
  B --> C
  F --> C
  C -->|"un autre fichier attend"| S
```

## Choisir le premier concept

Lancez le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>. Il donne une note pour chaque fichier qui attend, avec le nombre d’importations que vous aurez à réparer quand il changera de place :

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
...
passed; nothing awaits the owner
```

Commencez par le plus petit nombre : ici, *Order*.

- **Un fichier qui contient plusieurs idées doit d’abord être divisé**, chaque idée dans un fichier nommé d’après le dossier de son concept ;
- **Le code qui n’appartient à aucun concept reste où il est**, ainsi `main.rs`.

<details><summary>Le contrôle échoue avant que rien n’ait bougé</summary>

Un dossier peut déjà contenir des parties de son module, tel `src/order/parts.rs` à côté de `src/order.rs`. Ces parties sont derrière la cloison d’*Order* dès que la notice est là. Une importation qui mène de l’une d’elles dans le dossier d’un autre concept, ou à ce que contient `main.rs`, fait échouer le contrôle : réparez-la d’abord.

</details>

## Le déplacer

Déplacez le fichier par git, afin que son historique le suive, et construisez aussi les tests :

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo check --all-targets
```

Aucune importation qui mène au fichier n’est à changer, puisque `crate::order` le désigne toujours. Il en va autrement d’un chemin que le fichier donne sous forme de texte, tel `include_str!("../tests/a.sql")`, qui part du dossier du fichier. Un autre fichier peut aussi nommer celui-ci de la sorte, souvent dans un test.

Contrôlez à présent :

```console
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
...
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
```

`src/basket.rs` importe encore *Order* et ce n’est pas encore une erreur : il ne se trouve dans le dossier d’aucun concept. Lancez vos tests et validez :

```console
$ git add -A src
$ git commit -m "Move the code of Order into its folder"
```

Vous pouvez vous arrêter là pour aujourd’hui, ou pour un mois. *Order* est derrière sa cloison et le reste fonctionne comme avant.

## Déplacer le suivant et réparer ce qui franchit une cloison

Déplacez le fichier qui a maintenant le plus petit nombre et contrôlez :

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

Ce sont les deux importations que la note avait annoncées. *Basket* payait lui-même une commande et en écrivait le paiement. L’une et l’autre reviennent aux synchronisations<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup> : [Réparer une importation qui franchit une cloison](mend-an-import-that-crosses-a-wall.md) traite précisément de ces deux-là. Une fois ces importations réparées, l’arborescence devient :

```text
src/main.rs
src/basket/CONCEPT.md
src/basket/mod.rs
src/order/CONCEPT.md
src/order/mod.rs
src/syncs/mod.rs
src/syncs/paying_for_it.rs
src/syncs/receipt.rs
```

```console
$ four-loops check
...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

Validez selon le nombre de franchissements :

- **S’il y en a un ou deux, mettez le déplacement et la réparation dans un même commit**, afin que chaque commit passe le contrôle ;
- **S’il y en a davantage, remettez le fichier à sa place avec git et réparez-les pendant qu’il se trouve encore à côté de son dossier**, dans des commits à part. Déplacez-le en dernier, dans un commit qui ne change rien d’autre. Rien n’échoue dans l’intervalle et le nombre de la note diminue. L’historique du fichier est sauf aussi : git ne suit un fichier déplacé que tant que la moitié environ en reste inchangée.

Cherchez ensuite, dans le dossier que vous avez achevé, chaque `crate::` qui mène à un autre concept. Le nombre compte ce que le fichier importe et non ce qui l’importe : un concept déplacé peut en importer un qui se trouve encore à côté de son dossier et le contrôle n’en dit rien tant que celui-ci n’est pas déplacé à son tour.

## Savoir que vous avez fini

Vous avez fini quand il ne reste aucune note sur un dossier et que le dernier nombre de la ligne `walls:` ne compte plus que ce qui n’appartient à aucun concept, ici `main.rs`. Si ce nombre reste élevé, regardez les fichiers qu’il compte : il se peut qu’il y ait parmi eux une idée [qui n’a pas de notice](add-a-concept.md).

## En Python

Faites entrer le fichier dans le dossier, dont il devient le `__init__.py`, puis faites récrire la configuration des cloisons. `src/groceries/order.py` attendait à côté de `src/groceries/order/` :

```console
$ git mv src/groceries/order.py src/groceries/order/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

- **Validez la configuration avec le déplacement** : `git add -A src .four-loops`. `four-loops page` met le nouveau dossier derrière sa cloison dans [le fichier qu’un serveur peut lire](run-the-check-in-ci.md#contrôler-les-cloisons-en-intégration-continue-sans-four-loops) ;
- **Ajoutez un point à chaque importation relative du fichier**, puisqu’il se trouve maintenant un dossier plus bas : `from .config import LIMIT` devient `from ..config import LIMIT` et `from . import config` devient `from .. import config`. Une importation absolue, par exemple `from groceries.config import LIMIT`, reste telle quelle, ainsi que toute importation de `groceries.order` ;
- **Jusqu’au déplacement, ne mettez aucun `__init__.py` dans `src/groceries/order/`** : Python chargerait ce dossier au lieu d’`order.py`.

## En Clojure

`src/groceries/order.clj` est déjà réputé se trouver dans `src/groceries/order/`, puisque la place qu’il occupe est la seule d’où l’espace de noms `groceries.order` puisse être chargé. Les cloisons valent pour lui dès que vous acceptez la notice d’*Order* et aucune note ne compte ce qui attend. On répare donc ici les importations avant d’accepter et l’on ne déplace rien ensuite.

- **Proposez les notices et n’en acceptez encore aucune.** Le contrôle signale par une note chaque importation qui franchira une cloison une fois la notice acceptée, sans rien faire échouer.
- **Acceptez un concept à la fois**, lorsque [les importations entre lui et les concepts déjà acceptés sont réparées](mend-an-import-that-crosses-a-wall.md).
- **Ne déplacez un fichier que s’il se trouve ailleurs**, tel `src/groceries/util/orders.clj` : il va dans `src/groceries/order/`, avec son `ns` et chaque `require` qui le nomme.

## Voir aussi

- [Les cloisons entre les concepts](../reference/walls.md#du-code-à-côté-de-son-dossier) : comment compte le code placé à côté de son dossier ;
- [Dans un projet découpé en strates](in-a-project-cut-into-layers.md) : les mêmes déplacements, à l’intérieur d’une seule strate.

<!-- translates 7c8dbb4cfd24678a1500e3ea29a5fb1e135dcd5b -->
