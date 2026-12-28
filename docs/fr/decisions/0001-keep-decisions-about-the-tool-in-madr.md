---
status: accepted
date: 2026-12-20
---
# Garder les décisions sur l’outil dans des pages MADR

## Contexte et problème

four-loops consigne les arrêts (*rulings*) rendus sur les concepts<sup>[📚](../lexicon.md#concept "concept")</sup> d’un projet dans le recueil de celui-ci (*store*). Les raisons des choix faits dans four-loops même, par exemple celui d’assembler en un seul module les fichiers d’un recueil, se trouvent dans des plans que git ne suit pas et dans des commentaires. Qui clone le dépôt ne les trouve pas. Où faut-il les garder ?

## Options envisagées

* les plans seuls, comme auparavant
* des arrêts dans le recueil de concepts de four-loops même
* des pages à la manière de MADR, suivies par git

## Décision

Option retenue : « des pages à la manière de MADR », parce qu’un lecteur, un an plus tard, veut savoir d’une telle décision quelles autres solutions furent envisagées et ce qu’il en coûta, à quoi un arrêt ne ménage aucune place, et parce qu’il n’est besoin ici de rien de ce que fait un arrêt, comme d’autoriser un changement ou de retirer un nom.

Les pages suivent la forme courte de [MADR](https://adr.github.io/madr/), version 4. Une décision d’après laquelle agit un programme est un *arrêt* et demeure dans un recueil de concepts. Le statut est `proposed`, `accepted`, `rejected` ou `superseded by <page>`. Une page qui déferait ce que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> a décidé demeure `proposed` jusqu’à ce qu’il y réponde. On ne récrit pas une page acceptée : une autre prend sa place et son statut dit laquelle.

### Conséquences

* Pour : les raisons voyagent avec le code.
* Contre : les décisions se trouvent en deux endroits. On choisit entre eux selon qu’un programme agit ou non d’après la décision.
* Contre : aucune commande ne contrôle une page. Un statut que personne ne met à jour induit en erreur ; aussi y a-t-il peu de pages.

Les plans écrits avant cette page demeurent où ils sont. On ne reporte ici une raison que lorsqu’on en a de nouveau besoin.

<!-- translates f45d4179392d262b9304360ff2a2dbc9fe85b84c -->
