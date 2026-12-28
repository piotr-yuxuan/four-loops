---
status: accepted
date: 2026-12-20
---
# Garder les décisions sur l’outil dans des pages MADR

## Contexte et problème

four-loops consigne les arrêts (*rulings*) rendus sur les concepts<sup>[📚](../lexicon.md#concept "concept")</sup> d’un projet dans le recueil de celui-ci (*store*). Les raisons de four-loops même, par exemple pourquoi les fichiers d’un recueil sont assemblés en un seul module, se trouvent dans des plans que git ne suit pas et dans des commentaires. Quiconque clone le dépôt ne les trouve pas. Où faut-il les garder ?

## Options envisagées

* les plans seuls, comme auparavant
* des arrêts dans le recueil de concepts de four-loops même
* des pages à la manière de MADR, suivies par git

## Décision

Option retenue : « des pages à la manière de MADR », parce que ce qu’un lecteur veut savoir d’une telle décision un an plus tard, c’est ce qui fut envisagé d’autre et ce qu’il en coûta, à quoi un arrêt ne ménage aucune place, et parce que rien de ce que fait un arrêt, comme d’autoriser un changement ou de retirer un nom, n’est nécessaire ici.

Les pages suivent la forme courte de [MADR](https://adr.github.io/madr/), version 4. Une décision d’après laquelle agit un programme est un *arrêt* et demeure dans un recueil de concepts. Le statut est `proposed`, `accepted`, `rejected` ou `superseded by <page>`. Une page qui déferait ce que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> a décidé demeure `proposed` jusqu’à ce qu’il y réponde. Une page acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup> n’est pas récrite : une autre prend sa place et son statut dit laquelle.

### Conséquences

* Pour : les raisons voyagent avec le code.
* Contre : il y a deux endroits pour les décisions. Ce qui les sépare est de savoir si un programme agit d’après la décision.
* Contre : aucune commande ne contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> une page. Un statut que personne ne met à jour induit en erreur ; aussi y a-t-il peu de pages.

Les plans écrits avant cette page demeurent où ils sont. Une raison est portée ici quand on en a de nouveau besoin.

<!-- translates f45d4179392d262b9304360ff2a2dbc9fe85b84c -->
