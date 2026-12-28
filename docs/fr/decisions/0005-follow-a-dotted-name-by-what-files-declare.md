---
status: accepted
date: 2026-12-28
decision-makers: the owner
---
# Suivre un nom à points d’après ce que déclarent les fichiers, jamais d’après leur chemin

## Contexte et problème

En Rust ou en Python, une importation mène à un fichier par son chemin : `crate::order::session` est `src/order/session.rs`, compté depuis la racine d’une crate, que marque un `lib.rs`. En Clojure, une importation est un nom à points, `groceries.order.session`, et nul fichier ne marque le dossier à partir duquel on le compte : ce peut être `src/`, `src/clj/`, `core/src/` ou `test/`, selon ce que dit un fichier de construction qui est lui-même un programme. Comment le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> trouve-t-il le fichier auquel mène un tel nom ?

## Options envisagées

* la fin du chemin : `groceries.order` est tout ce qui s’achève par `groceries/order.clj`
* les dossiers de sources, lus dans `deps.edn` ou `project.clj`, ou nommés dans `four-loops.toml`
* ce que déclare chaque fichier : le `ns` placé à sa tête

## Décision

Option retenue : « ce que déclare chaque fichier », parce que Clojure lui-même s’y tient et que cette voie fut sûre là où les chemins ne l’étaient pas. Dans treize projets en Clojure, la fin des chemins mena 206 fois sur 1 222 à un mauvais fichier. Les déclarations ne manquèrent aucun des 7 673 noms qu’un second lecteur, écrit à part, trouva requis dans 3 421 fichiers.

Toute source que git voit est connue, où qu’elle soit, et non celles-là seules que juge le contrôle. Quand on en laissait de côté, 31 des 76 franchissements annoncés dans un projet étaient faux : les noms menaient à des classes écrites en Java, rangées dans un dossier à part.

Il en découle trois choses.

* **Le fichier le plus proche compte, quand plusieurs déclarent le même nom.** Ce sont presque toujours des exemples ou des copies, dont chacun désigne le sien.
* **Chaque fichier est lu tout entier pour y trouver son `ns`.** N’en lire que la tête va quelque dix fois plus vite. On y perdait, sans que rien le dît, l’espace de noms d’un fichier dont le `ns` vient après un `(comment ...)` qui en contient un autre. Les 234 fichiers d’un grand projet prennent en tout 0,15 s : l’affaire peut attendre qu’une mesure l’exige.
* **Un nom qu’aucun fichier ne déclare appartient à une autre bibliothèque.** Rien ne distingue de celui d’une bibliothèque un espace de noms engendré que git ignore.

Une classe écrite en Java fait exception. Sa source n’est pas lue et on la reconnaît à la fin de son chemin. Quand four-loops lira Java, la ligne `package` du fichier devra en tenir lieu.

### Conséquences

* Pour : aucun réglage n’a à dire où sont les sources.
* Pour : un langage à venir peut se lire de la même manière, par la ligne `package` en Java et par `tsconfig.json` en TypeScript.
* Contre : un contrôle lit des fichiers qu’il ne juge pas et s’arrête quand l’un d’eux ne peut être lu.
* Contre : aucune importation ne mène à un fichier dont le `ns` ne peut être lu, jusqu’à ce qu’on le répare.

<!-- translates feba2ae6b2aa979a561f13669b60051b96ab3f96 -->
