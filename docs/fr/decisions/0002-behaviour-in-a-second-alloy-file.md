---
status: proposed
date: 2026-12-20
decision-makers: the owner, whose earlier ruling it would change
---
# Modéliser le comportement dans un second fichier d’Alloy et, seulement après lui, en TLA+

## Contexte et problème

Un recueil de concepts<sup>[📚](../lexicon.md#concept "concept")</sup> (*concept store*) dit en Alloy ce que veulent dire les mots du projet, sans tenir compte du temps. Le 19 décembre 2026, le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> rendit un arrêt (*ruling*) : four-loops ne vérifie aucune propriété temporelle et TLA+ est remis à plus tard. Le 20 décembre, il demanda si l’emploi conjoint d’Alloy et de TLA+ serait « utile, bien circonscrit, cohérent, puissant », ayant vu que [Grace Commons](https://github.com/scottromack/grace-commons/blob/main/evidence/verify.md) en usait ainsi : un fichier d’Alloy y vérifie un seul état des enregistrements, un fichier de TLA+ ce qui se passe d’un pas à l’autre.

## Options envisagées

* les concepts seuls, sans aucun modèle du comportement
* un second fichier d’Alloy, à côté du recueil, pour un acte à la fois
* TLA+ à côté d’Alloy, comme partie de four-loops

## Décision

Option retenue : « un second fichier d’Alloy », dans cet ordre :

1. Le recueil de concepts reste tel qu’il est. Aucun `var` n’y figure et `four-loops check` ne pose aucune question sur le temps.
2. Quand un acte d’un projet mérite d’être vérifié, tel un retrait, une fusion ou une acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup>, écrire un petit modèle de cet acte avec le `var` propre à Alloy, dans un fichier *à côté* du recueil et non dedans, avec les mots du recueil.
3. Recourir à TLA+, ou à Quint, pour l’acte dont le déroulement est long ou les participants nombreux, comme lorsqu’on synchronise une copie avec une source qui change entre-temps. L’interdiction est levée, mais on ne construit rien pour cela dans four-loops tant qu’aucun projet ne connaît un tel acte.

Les quatre mots du propriétaire, pesés pour TLA+ à l’intérieur de four-loops aujourd’hui :

| | |
|---|---|
| Utile | Pour des protocoles, oui. L’un des projets du propriétaire, qui suit une source distante, en a peut-être un. |
| Bien circonscrit | Oui, comme fichier qui ne fait que lire les mots du recueil. |
| Cohérent | Non, pas de lui-même. Dans Grace Commons, chaque langage déclare ses propres types et les deux ont en commun les étiquettes des règles en anglais. Rien de ce que décrivent ses pages ne vérifie un fichier d’après l’autre. Une même idée définie deux fois, sans rien qui maintienne l’accord des deux définitions, voilà ce que four-loops est fait pour empêcher. |
| Puissant | Plus qu’il n’en a fallu jusqu’ici, au prix d’un second langage auquel le propriétaire devrait se fier sans le lire. |

### Ce que montra un essai

Cette page fut mise à l’épreuve sur un acte de four-loops même : comment un changement de la spécification attend que le propriétaire accepte l’arrêt qui l’autorise ([acceptance.als](../../decisions/acceptance.als)). Un agent propose un arrêt et change la spécification sous son couvert ; le propriétaire accepte, ou non. La question est de savoir si le recueil peut réussir son contrôle avec une spécification que le propriétaire n’a jamais lue.

| Conception | Est-ce possible ? | Essayé jusqu’à |
|---|---|---|
| Le contrôle demande si le verrou (*lock*) nomme un arrêt que le propriétaire a accepté | **oui** | 3 arrêts, 8 pas |
| Le contrôle demande si le propriétaire a accepté la spécification telle qu’elle est, par son empreinte | non | 5 arrêts, 12 pas |
| La même, mais l’empreinte est conservée même quand on n’a pas montré le texte au propriétaire | **oui** | 3 arrêts, 8 pas |

Chaque réponse vint en moins de trois secondes. La deuxième ligne fut exécutée à part, à cette taille : le fichier demande 4 arrêts et 10 pas, afin de rester rapide. L’essai enseigna deux choses. La première conception était fausse avant qu’une seule ligne en fût écrite et aucun test ne l’eût dit, puisque chacun de ses pas était juste en lui-même. En outre, un modèle répond à la question qu’on lui pose : la première version de celui-ci demandait si chaque changement *citait* un arrêt accepté et disait que tout allait bien, moyennant deux retouches. Deux lecteurs demandèrent alors si le propriétaire avait *lu* chaque changement et le modèle trouva aussitôt la faille. Le second fichier vaut son prix, mais il ne remplace pas les lecteurs.

### Conséquences

* Pour : il n’y a qu’un seul langage et qu’un seul vocabulaire, sans rien à traduire.
* Pour : le recueil de concepts reste petit et chacune de ses vérifications s’applique encore.
* Contre : aucune vérification ne lie les deux fichiers ; un concept renommé dans le recueil garde son ancien nom dans le modèle. Un tel modèle est une pièce datée à l’appui d’une décision, non un garde-fou.
* Contre : Alloy ne répond que pour un nombre borné de choses et de pas et ralentit à mesure que croissent les unes et les autres ; la première version de l’essai prit 95 secondes à douze pas.

### Confirmation

Dans `nix develop`, depuis la racine du dépôt, cette commande dit, pour chaque question, si Alloy a trouvé un déroulement possible (`SAT`) ou aucun (`UNSAT`) :

```console
$ java -jar "$FOUR_LOOPS_ALLOY_JAR" exec -f -o /tmp/acceptance docs/decisions/acceptance.als
```

## Le pour et le contre des options

### Les concepts seuls

* Pour : c’est ce qui donne le moins à entretenir.
* Contre : quatre des fautes trouvées dans l’un des projets du propriétaire n’apparaissaient que dans la durée.

### TLA+ à côté d’Alloy, comme partie de four-loops

* Pour : il explore de longs déroulements et se laisse comparer aux exécutions enregistrées d’un programme.
* Contre : il faut énoncer de nouveau, dans un autre langage, chaque concept dont un comportement a besoin.
* Contre : ses outils s’ajouteraient à Java, à Alloy et aux solveurs<sup>[📚](../lexicon.md#solveur "solver")</sup> d’Alloy, que l’utilisateur installe déjà.

<!-- translates d6c4ca97f75f67e3a185e630d07b5fba1edc1b04 -->
