---
status: accepted
date: 2026-12-28
decision-makers: the owner
---
# Accueillir un langage par un match exhaustif partout où les langages diffèrent

## Contexte et problème

four-loops lit Rust et Python et devra lire Clojure, TypeScript et Java. Le code demandait si un fichier était en Rust et, sinon, le tenait pour du Python. Un troisième langage aurait passé pour du Python sans que rien le dît : le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> aurait annoncé d’un fichier en Java qu’il devait devenir `__init__.py`. Le compilateur nommait quatre des endroits à compléter pour un nouveau langage et se taisait sur les autres.

Pour four-loops, un langage se compose de quatre choses, dont chacune a déjà sa place. Les noms que contient une source se lisent dans `src/shared/source/` ; ses importations, dans `src/wall/` ; le projet que donne `four-loops init`, dans `template/` ; et ce qu’on en dit, dans `docs/reference/`. Comment accueillir un nouveau langage sans oublier aucun endroit ?

## Options envisagées

* la question « Rust, ou bien Python », avec une branche de plus pour chaque langage
* un trait que chaque langage implémente, ou un registre où chacun est inscrit
* un dossier pour chaque langage, avec tout ce que four-loops en sait
* un `match` exhaustif sur le langage, partout où un choix en dépend

## Décision

Option retenue : « un `match` exhaustif », parce que le compilateur refuse alors de construire four-loops tant que chaque choix n’a pas sa réponse pour le nouveau langage. Que l’on ajoute un langage et rien d’autre, il nomme neuf endroits.

Un dossier pour chaque langage et un trait qui rassemble les mêmes choses échouent pour la même raison. *Wall*, la cloison<sup>[📚](../lexicon.md#cloison "wall")</sup>, sait seul juger les importations, tandis que les noms d’une source sont une valeur que tout concept<sup>[📚](../lexicon.md#concept "concept")</sup> peut lire. Pour réunir les deux, le dossier partagé devrait connaître les cloisons, ce que four-loops refuse aux autres projets. Avec un registre, en outre, on ne découvrirait une réponse manquante qu’à l’exécution du programme et non à sa construction.

Ce que les langages ont bel et bien en commun ne s’écrit qu’une fois, hors du `match` : la manière de trouver les noms qu’ajoute une modification et celle de décider si un endroit peut en importer un autre. On ne réunit pas en un seul les lecteurs eux-mêmes, puisque ce qui est une importation en Clojure ne ressemble à rien de ce que connaît Python.

### Conséquences

* Pour : qui ajoute un langage est conduit d’endroit en endroit par le compilateur.
* Pour : ce que l’on sait d’un langage sur un point donné tient en un fichier, `clojure.rs` à côté de `rust.rs` et de `python.rs`.
* Contre : pour voir tout ce que four-loops fait d’un langage, il faut ouvrir plusieurs dossiers.
* Contre : deux langages ajoutés en même temps changent les mêmes lignes et l’on doit fusionner soi-même le second. Mieux vaut les ajouter l’un après l’autre.
* Contre : le compilateur ne voit que le code. Les fichiers auxquels se reconnaît un projet déjà là, tel `Cargo.toml`, ne forment qu’une simple liste ; le gabarit et les pages de référence ne sont pas du code : il faut encore parcourir la liste de ce que demande un langage.

<!-- translates f327ce6f82853160fa2ee2a650bc120dd054e893 -->
