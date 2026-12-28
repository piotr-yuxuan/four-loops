---
status: accepted
date: 2026-12-28
decision-makers: the owner
---
# Accueillir un langage par un match exhaustif partout où les langages diffèrent

## Contexte et problème

four-loops lit Rust et Python et devra lire Clojure, TypeScript et Java. Le code demandait si un fichier était en Rust et, sinon, le tenait pour du Python. Un troisième langage aurait passé pour du Python sans que rien le dît : le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> aurait annoncé d’un fichier en Java qu’il devait devenir `__init__.py`. Le compilateur nommait quatre des endroits qu’un nouveau langage doit remplir et se taisait sur les autres.

Un langage est quatre choses pour four-loops et chacune a déjà sa place. Les noms que contient une source se lisent dans `src/shared/source/` ; ses importations, dans `src/wall/` ; le projet que donne `four-loops init`, dans `template/` ; et ce qu’on en dit, dans `docs/reference/`. Comment un nouveau langage doit-il entrer, pour qu’aucun endroit ne soit oublié ?

## Options envisagées

* la question « Rust, ou bien Python », avec une branche de plus pour chaque langage
* un trait que chaque langage implémente, ou un registre où chacun est inscrit
* un dossier pour chaque langage, avec tout ce que four-loops en sait
* un `match` exhaustif sur le langage, partout où un choix en dépend

## Décision

Option retenue : « un `match` exhaustif », parce que le compilateur refuse alors de construire four-loops tant que chaque choix n’a pas sa réponse pour le nouveau langage. Avec un langage de plus et rien d’autre, il nomme neuf endroits.

Un dossier pour chaque langage et un trait qui rassemble les mêmes choses échouent pour une seule raison. La façon de juger les importations n’est connue que de *Wall*, la cloison<sup>[📚](../lexicon.md#cloison "wall")</sup>, et les noms d’une source sont une valeur que tout concept<sup>[📚](../lexicon.md#concept "concept")</sup> peut lire. Pour tenir les deux ensemble, le dossier partagé devrait connaître les cloisons, ce que four-loops refuse aux autres projets. Un registre, en outre, découvrirait qu’une réponse manque pendant que le programme s’exécute et non quand on le construit.

Ce que les langages ont bel et bien en commun est écrit une seule fois, hors du `match` : comment se trouvent les noms qu’ajoute une modification et si un endroit peut en importer un autre. Les lecteurs eux-mêmes ne sont pas réunis en un seul, puisque ce qui est une importation en Clojure ne ressemble à rien de ce que connaît Python.

### Conséquences

* Pour : qui ajoute un langage est conduit d’endroit en endroit par le compilateur.
* Pour : ce que l’on sait d’un langage sur un point donné tient en un fichier, `clojure.rs` à côté de `rust.rs` et de `python.rs`.
* Contre : pour voir tout ce que four-loops fait d’un langage, il faut ouvrir plusieurs dossiers.
* Contre : deux langages ajoutés en même temps changent les mêmes lignes et le second doit être fusionné à la main. Mieux vaut les ajouter l’un après l’autre.
* Contre : le compilateur ne voit que le code. Les fichiers qui montrent qu’un projet est déjà là, tel `Cargo.toml`, sont une simple liste ; le gabarit et les pages de référence ne sont pas du code : il faut encore parcourir une liste de ce dont un langage a besoin.

<!-- translates f327ce6f82853160fa2ee2a650bc120dd054e893 -->
