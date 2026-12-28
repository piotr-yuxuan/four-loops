# Lancer le contrôle en intégration continue et avant chaque commit

Au terme de ce guide, `four-loops check` fera partie des contrôles de votre projet : sur votre machine avant chaque commit et en intégration continue (CI), où four-loops n’est pas nécessairement installé. Suivez ce guide dès que des agents ou des personnes valident des changements dans un projet qui a des notices<sup>[📚](../lexicon.md#notice "entry")</sup>, afin qu’une importation qui franchit une cloison<sup>[📚](../lexicon.md#cloison "wall")</sup>, ou une page des mots qui n’est plus à jour, n’aille pas plus loin.

Ce que l’intégration continue peut juger dépend de ce que vous y installez :

```mermaid
flowchart TD
  F{"four-loops est-il installé en intégration continue ?"} -->|"oui"| J{"Java et Alloy aussi ?"}
  J -->|"oui"| A["Elle juge les notices, les cloisons et les assertions"]
  J -->|"non"| U["Elle juge les notices et les cloisons. S’il y a des assertions et aucune erreur, elles sont indécises : code de sortie 3"]
  F -->|"non"| L{"Quel langage ?"}
  L -->|"Python"| I["import-linter juge les cloisons"]
  L -->|"Rust ou Clojure"| N["L’intégration continue ne juge rien de tout cela, votre machine le fait"]
```

## L’ajouter au contrôle du projet

Ajoutez une ligne à la commande qui contrôle tout dans votre projet. `four-loops init` donne à un nouveau projet un `Makefile` qui contient déjà cette ligne ; pour un projet qui a du code, elle l’affiche. Avec `make` :

```make
check:
	@if command -v four-loops >/dev/null; then four-loops check; else echo "four-loops is not installed: entries and walls not checked"; fi
```

Sur votre machine, `make check` se termine désormais par le verdict sur les concepts<sup>[📚](../lexicon.md#concept "concept")</sup> :

```console
$ make check
claims: 11 of 11 checks passed in ...
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

Sur une machine sans four-loops, telle que celle de l’intégration continue ou de quelqu’un qui ne fait que vous envoyer un correctif, la commande le dit et réussit :

```console
$ make check
four-loops is not installed: entries and walls not checked
```

<details><summary>Chaque fichier de votre projet doit porter une ligne de licence</summary>

Dans `four-loops.toml`, mettez-la en tête, en commentaire : `# SPDX-License-Identifier: MIT`. Laissez `.four-loops/` hors du contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> qui exige cette ligne : four-loops est seul à y écrire et ne la garderait pas.

</details>

## Choisir ce qui fait échouer la construction

Faites lire à vos scripts le code de sortie et non le texte :

| Code de sortie | Sens | La construction |
|---|---|---|
| 0 | Le contrôle a réussi, même si quelque chose attend le propriétaire | se poursuit |
| 1 | Il y a une erreur à réparer | échoue |
| 2 | Le contrôle n’a pu avoir lieu : pas de `four-loops.toml` au-dessus de ce dossier, ou des réglages illisibles | échoue |
| 3 | Indécis : il y a des assertions et pas d’Alloy pour les vérifier, ou pas assez de temps | à votre choix |

- **Une notice qui attend un assentiment ne fait jamais échouer une construction.** Un agent peut achever son travail pendant que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> dort.
- **Pour laisser passer les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> indécises**, et rien d’autre, quand l’intégration continue dispose de four-loops mais non de Java ni d’Alloy, écrivez `four-loops check || [ $? -eq 3 ]`.

## Contrôler les cloisons en intégration continue sans four-loops

En Python, faites installer [import-linter](https://import-linter.readthedocs.io) par l’intégration continue, qui le lancera sur le fichier que `four-loops page` écrit dans `.four-loops/walls/`, ici pour des paquets qui se trouvent dans `src/` :

```console
$ pip install import-linter
$ PYTHONPATH=src lint-imports .four-loops/walls/import-linter.ini
...
Contracts: 8 kept, 0 broken.
```

- **Lancez `four-loops page` avant le commit et validez le fichier comme le reste.** `check` se borne à noter que le fichier n’est plus à jour et l’intégration continue jugerait d’après les anciennes cloisons.
- **Il voit [un peu moins](../reference/walls.md#les-cloisons-sur-un-serveur-sans-four-loops) que `four-loops check`**, qui demeure le juge sur votre machine.

En Rust comme en Clojure, ce fichier n’existe pas : pour contrôler les cloisons en intégration continue, installez-y four-loops.

## Contrôler avant chaque commit

Mettez le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> de git (*hook*) dans un fichier que le projet conserve, `.githooks/pre-commit` :

```sh
#!/bin/sh
# Before each commit: the concepts' entries, claims and walls, where four-loops is installed.
if command -v four-loops >/dev/null; then
    four-loops check
else
    echo "four-loops is not installed: entries and walls not checked"
fi
```

Rendez-le ensuite exécutable et indiquez à git où il se trouve. La seconde ligne est à lancer une fois dans chaque clone :

```console
$ chmod +x .githooks/pre-commit
$ git config core.hooksPath .githooks
```

git cherche désormais tous ses guichets dans ce dossier et non plus dans `.git/hooks/` : déplacez-y ceux que vous avez. Une importation qui franchit une cloison n’entre plus dans un commit :

```console
$ git commit -am "Pay from the basket"
error: wall: src/basket/mod.rs:3: `crate::order::Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
...
failed: 1 error
```

- **Il y faut une fraction de seconde** quand aucune assertion n’a changé, puisque Alloy n’est alors pas lancé.
- **Il lit les fichiers tels qu’ils se trouvent dans le dossier** et non tels qu’ils sont indexés : une erreur dans un fichier que vous avez laissé hors du commit l’arrête aussi.

## Voir aussi

- [Commandes](../reference/commands.md#codes-de-sortie) : les codes de sortie, au complet ;
- [Réparer une importation qui franchit une cloison](mend-an-import-that-crosses-a-wall.md) ;
- [Accélérer Alloy](speed-up-alloy.md), si la vérification des assertions changées est lente.

<!-- translates 0ab9b692895d4db75cdb07ebc92daf10e45dce49 -->
