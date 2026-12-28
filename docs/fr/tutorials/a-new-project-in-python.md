# Un nouveau projet en Python

Au terme de cette leçon, vous saurez dire en mots simples ce qu’est une idée de votre programme, faire lire ces mots à chaque agent avant qu’il n’écrive et reconnaître la place d’un morceau de code quand deux idées se rencontrent. Vous l’apprendrez sur un petit programme qui fait les commissions : vous l’écrirez vous-même, vous vous heurterez à la cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> qui sépare ses deux idées et vous les réunirez là où il convient.

Pour chaque idée d’un programme, four-loops conserve un court texte que les agents lisent avant d’écrire. Il offre [trois voies](../../../README.fr.md#choisir-votre-voie), dont chacune contient la précédente :

- **Les mots** : les textes seuls. [Votre premier mot](your-first-word.md) enseigne cette voie ; c’est la leçon la plus courte.
- **Les mots et les cloisons** : chaque idée a aussi son dossier et le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> trouve toute importation qui mène de l’un à l’autre. **C’est la voie qu’enseigne cette leçon.**
- **Les mots, les cloisons et les assertions**<sup>[📚](../lexicon.md#assertion "claim")</sup> : un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> s’efforce en outre de mettre en défaut quelques phrases des textes. [Un projet existant en Rust](an-existing-project-in-rust.md) l’enseigne.

Comptez une demi-heure environ. Il vous faut `git`, `make`, Python 3.11 ou plus récent et `four-loops`, accompagné de Java et d’Alloy ([Installer four-loops](../how-to/install-four-loops.md)). Les cloisons se passent de ces deux derniers, mais l’exemple fourni avec un nouveau projet comporte des assertions et, sans eux, le premier contrôle ci-dessous ne passe pas. Vous n’avez besoin aujourd’hui d’aucun agent, ni de rien connaître de four-loops.

Voici le chemin :

```mermaid
flowchart LR
  accept["Accepter l’idée<br/>fournie avec<br/>le projet"] --> write["Écrire le texte<br/>d’une seconde idée"]
  write --> cross["Écrire son code :<br/>le contrôle échoue"]
  cross --> join["Réunir les idées :<br/>le contrôle réussit"]
  join --> run["Lancer le<br/>programme"]
```

Tapez chaque commande qui suit un `$`. Ce qu’elle affiche figure au-dessous, où `...` tient lieu de ce que l’on omet ou qui diffère sur votre machine. Quand la page donne un fichier, enregistrez-le en entier, sous le chemin inscrit au-dessus. Six questions jalonnent le chemin : répondez à chacune par vous-même avant d’en déplier la réponse, car l’étape suivante en dépend.

## Commencer le projet

Créez un dossier qui contienne un dépôt git, entrez-y et demandez à four-loops un projet en Python :

```console
$ git init -q groceries
$ cd groceries
$ four-loops init python
created: .claude/agents/careful-reader.md
...
created: tests/test_order.py
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

four-loops nomme chaque fichier qu’il a créé. Trois endroits vous intéressent aujourd’hui :

- `src/groceries/` contient le programme, à raison d’un dossier par idée. Il n’y en a qu’un pour l’instant, `order/`.
- `AGENTS.md` est ce qu’un agent lit avant toute autre chose.
- `four-loops.toml` dit à four-loops où regarder :

```console
$ cat four-loops.toml
# Where four-loops finds this project's concepts; the paths are from this file.
concepts = "src/groceries"
syncs = "src/groceries/syncs"
shared = "src/groceries/shared"
```

Tout fonctionne déjà. Demandez au projet de se contrôler lui-même :

```console
$ make check
...
Ran 2 tests in ...

OK
awaiting the owner: acceptance: Order was never accepted
claims: 14 of 14 checks passed in ...
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

Le projet a d’abord exécuté les tests, puis `four-loops check`. Ce contrôle a réussi et signale qu’une chose attend le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. Le propriétaire, c’est vous. Les *claims*, ou assertions, sont les phrases qu’un solveur s’est efforcé de mettre en défaut : remettez-les à [un autre jour](../why/what-a-claim-is-worth.md). Les *walls*, ou cloisons, se dressent entre les idées et vous vous heurterez plus bas à l’une d’elles.

Confiez ce début à git :

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## Lire une idée et la faire vôtre

Ce qui vous attend, c’est *Order*, la commande que l’on passe et que l’on paie : telle est l’idée fournie avec le projet. four-loops appelle chaque idée un **concept**<sup>[📚](../lexicon.md#concept "concept")</sup> et le fichier qui en dit le sens, une **notice**<sup>[📚](../lexicon.md#notice "entry")</sup>. Lisez celle-ci d’un bout à l’autre :

```console
$ cat src/groceries/order/CONCEPT.md
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when. An order is
paid once.

## State

- For each order: its items, when it was placed and, once it is paid, its payment.

## Actions

- place (items): a new order for these items waits to be paid.
- pay (order, payment): the order is paid, with this payment.

## Words to use

- order
- payment

## Words to avoid

- purchase: say order
- transaction: say payment
- status: say payment, once the order is paid

## What it is not

What somebody is still choosing, nor the delivery of what they bought.

## Done here and nowhere else

Deciding whether an order is paid.
```

Elle ne contient ni code, ni rien dont seul un programmeur puisse juger. Le but (*Purpose*) dit à quoi sert *Order*. Le *principe de fonctionnement* (*Operational principle*) est un bref récit où on le voit à l’œuvre. La dernière section dit ce qu’aucune autre partie du programme n’a le droit de faire : décider si une commande est payée.

**Question 1.** On demande à un agent de montrer ce que coûtèrent les dernières commissions. Il s’apprête à écrire une fonction `purchase_status`, qui renvoie `"paid"`, `"pending"` ou `"partly paid"`. Quelles lignes de cette notice s’y opposent ?

<details><summary>Réponse</summary>

Trois.

- **Le nom** : *purchase: say order* (au lieu de *purchase*, l’achat, dites *order*) et *status: say payment* (au lieu de *status*, le statut, dites *payment*).
- **Les réponses** : une commande est payée, *once*, une seule fois, ou elle attend de l’être. Il n’existe pas de *partly paid*, de commande payée en partie.
- **L’endroit** : *Deciding whether an order is paid* (décider si une commande est payée) se fait dans *Order* et nulle part ailleurs, de sorte qu’une fonction placée ailleurs peut demander à une commande son paiement, mais non inventer une réponse de son cru.

Si vous voulez des commandes qui se paient en deux fois, c’est d’abord la notice qu’il faut changer ; à vous d’en décider.

</details>

Est-ce là une idée dont votre programme ait besoin ? Oui. Faire vos commissions, c’est passer une commande et la payer ; vous voudrez ensuite savoir ce que vous avez payé. Faites donc cette idée vôtre, par `four-loops accept`.

L’écran se remplit et le texte que vous venez de lire n’y vient qu’en second, car deux fichiers s’y succèdent. Le premier, `CONCEPT.als`, contient les assertions, à l’intention du solveur : vous n’avez pas à les lire. Le second est la notice même. Au-dessus des deux figure ce qu’a trouvé le solveur, *its claims hold* (ses assertions tiennent), avec le nombre des phrases qu’elles citent. Les autres phrases, personne ne les a éprouvées : c’est à vous d’en juger.

Puis four-loops attend devant un `>`. En tapant `yes`, vous dites que les phrases de la notice rendent bien votre pensée :

```console
$ four-loops accept

Order, in src/groceries/order/ (1 of 1)

As it stands, its claims hold: no case was found against them. They quote 2 of its sentences.
You have not accepted it yet.
This is its whole text.

---- CONCEPT.als, for the solver: you need not read it
-- Order: the sentences of CONCEPT.md, each stated so that it can break.
...
-- "An order is paid once."
assert PaidOnce {
...
---- CONCEPT.md
# Order
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes
Accepted: Order.
...
```

La dernière ligne affichée est une commande qui consigne votre acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> dans git. Vous pouvez la coller. Comme rien d’autre n’a changé depuis votre dernier commit, les lignes que voici reviennent au même, en plus court :

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

Désormais, *Order* a le sens que vous avez accepté. Chaque texte d’un projet suit le même chemin :

```mermaid
stateDiagram-v2
  direction LR
  state "Il vous attend" as awaits
  state "Il est accepté" as accepted
  [*] --> awaits: vous ou un agent<br/>écrivez un texte
  awaits --> accepted: vous le lisez<br/>et tapez yes
  accepted --> awaits: un mot change, ou un agent<br/>propose un autre texte
```

`check` passe dans les deux états, puisque ce qui vous attend est une décision et non une faute. Un agent fait ses propositions dans un fichier placé à côté de la notice, `CONCEPT.proposed.md`, et ce que vous avez accepté vaut jusqu’à ce que vous ayez tapé un nouveau `yes`. [Pourquoi vous seul acceptez un sens](../why/why-only-you-accept.md) dit pour quelle raison aucun agent n’a le droit de le taper à votre place.

## Écrire une idée vous-même

Le programme a une seconde idée et, celle-là, personne ne l’a écrite pour vous : ce que vous êtes sur le point d’acheter. Dans les programmes de la plupart des magasins, elle répond à cinq noms. Écrivez vous-même sa notice, dans un nouveau dossier, afin qu’ici elle n’en ait qu’un, *Basket*, le panier. Les titres sont ceux que vous venez de lire.

`src/groceries/basket/CONCEPT.md` :

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## State

- For each item in the basket: how many of it.

## Actions

- put (item): one more of this item is in the basket.
- take out (item): one fewer is.
- empty: nothing is left in it.

## Words to use

- basket
- item: one thing to buy, such as milk

## Words to avoid

- cart: say basket
- trolley: say basket
- bag: say basket
- product: say item

## What it is not

A list of what is needed at home, nor a record of what was bought.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

**Question 2.** Votre panier contient du lait ; vos commissions de la semaine passée se composaient de lait et d’œufs. Vous les rachetez. D’après votre notice, que montre le panier et que payez-vous ?

<details><summary>Réponse</summary>

Deux cartons de lait et les œufs : les articles de la semaine passée *join those that are there*, rejoignent ceux qui s’y trouvent. Vous payez cela et rien d’autre, puisque l’on paie ce que montre le panier. Si le second carton est de trop, vous le voyez et vous l’en retirez.

Sans la notice, un agent aurait dû deviner chacun de ces points. Les tests que vous écrirez plus bas obligeront le programme à s’y tenir.

</details>

Faites maintenant connaître le nouveau mot aux agents. `four-loops page` lui consacre une ligne de plus dans `AGENTS.md` et place à côté de la notice un fichier qui la donne en entier à tout agent qui ouvre ce dossier.

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

Tout agent qui se met ici à l’ouvrage lit cette ligne avant d’écrire.

**Question 3.** Vous avez écrit vous-même chaque mot de cette notice. Au prochain contrôle, quelque chose vous attendra-t-il ?

<details><summary>Réponse</summary>

Oui, *Basket*. four-loops trouve un texte dans un fichier et ne peut savoir qui l’a écrit : vous, un agent ou un collègue. Un texte est vôtre dès lors que vous l’avez accepté, quel qu’en soit l’auteur.

</details>

Lancez de nouveau le contrôle :

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
claims: 14 of 14 checks passed
walls: 4 files and 0 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; 1 awaits the owner: `cd '.../groceries' && four-loops accept`
```

Acceptez la notice, comme vous l’avez fait tout à l’heure pour l’autre :

```console
$ four-loops accept

Basket, in src/groceries/basket/ (1 of 1)
...
> yes, and there is only one
Accepted: Basket.
...
$ git add -A
$ git commit -q -m "Say what a basket is"
```

Ce que vous ajoutez après votre *yes* est conservé avec lui, pour le jour où vous en chercherez la raison. Votre programme a désormais deux idées, chacune dans un fichier qui se lit en une minute ; la seconde n’a pas encore de code.

## Écrire le code et se heurter à une cloison

D’ordinaire, un agent prend ici le relais. Tenez aujourd’hui son rôle, pour voir ce qu’il rencontrera. On vous demande de *faire en sorte que l’on puisse payer ses commissions*. Vous songez d’abord à un nouveau type, `CheckoutCart`, flanqué peut-être d’un `TransactionManager`. Mais vous avez lu `AGENTS.md` : on dit ici *basket* et *payment* ; c’est *Order* qui décide ce qui est payé. Pour le fichier que vous écrivez, vous empruntez donc à *Order* son `Order` et son `Payment` :

`src/groceries/basket/__init__.py` :

```python
"""Basket: what somebody is about to buy, so that they pay for what they see and for nothing else.

`CONCEPT.md`, beside this file, says what that means.
"""

from collections import Counter
from collections.abc import Iterable
from datetime import datetime

from groceries.order import Order, Payment


class Basket:
    def __init__(self) -> None:
        self._items: Counter[str] = Counter()

    def put(self, items: Iterable[str]) -> None:
        """Puts these items in, beside those that are there."""
        self._items.update(items)

    def take_out(self, item: str) -> None:
        self._items -= Counter([item])

    def shows(self) -> tuple[str, ...]:
        """Every item in the basket, as many times as it is there."""
        return tuple(sorted(self._items.elements()))

    def pay(self, pence: dict[str, int], now: datetime) -> Order:
        """Pays for what the basket shows, and empties it."""
        order = Order.place(self.shows(), now)
        order.pay(Payment(sum(pence[item] for item in order.items), now))
        self._items.clear()
        return order
```

Le code est soigné et il marcherait.

**Question 4.** Le code dit *order* et *payment*, comme il le doit. Pourtant, l’une de ses lignes fait ce que la notice d’*Order* réserve à *Order* seul. Laquelle ?

<details><summary>Réponse</summary>

`order.pay(Payment(...))`, dans la dernière fonction : par elle, un panier décide qu’une commande est payée. Pour le dire, le fichier importe deux noms d’*Order* ; c’est là ce que le contrôle peut voir.

</details>

Voyez ce qu’en dit le projet :

```console
$ four-loops check
note: wall: .four-loops/walls/import-linter.ini is out of step with the entries: run `four-loops page`, then commit what it writes
error: wall: src/groceries/basket/__init__.py:10: 2 imports cross the wall between basket and order: `groceries.order.Order`, `groceries.order.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 14 of 14 checks passed
walls: 5 files and 2 imports read, 1 file in no concept's folder: src/groceries/__init__.py
failed: 1 error
```

Deux importations, une seule faute. Entre deux concepts, quels qu’ils soient, se dresse une **cloison** : le code de l’un n’importe jamais celui de l’autre. Cette seule ligne suffirait pour que nul ne pût plus lire, éprouver ni changer *Basket* sans *Order*.

La note au-dessus de l’erreur est affaire d’intendance et ne fait rien échouer. Le dossier contient désormais du code, ce dont doit tenir compte un fichier que four-loops écrit pour un autre outil : vous en laisserez le soin à `four-loops page` dans un instant.

**Question 5.** Supposez que vous ayez cédé à votre premier mouvement et écrit un `CheckoutCart` et un `TransactionManager` dans `basket/`, sans rien importer. Qu’aurait dit le contrôle ?

<details><summary>Réponse</summary>

Rien : il aurait réussi. Comme aucune importation ne franchit la cloison, il ne peut rien voir ; le programme répondrait pourtant en deux endroits à chacune de ces deux questions, *que suis-je sur le point d’acheter ?* et *qu’ai-je payé ?*

Contre cela, vous disposez des mots. Un agent lit d’abord dans `AGENTS.md` les lignes de *Basket* et d’*Order* et, dans Claude Code, reçoit un rappel quand il ajoute un type dont le nom contient *cart* ou *transaction*. Ces lignes et ce rappel l’avertissent sans l’arrêter. [Une idée, un nom](../why/one-idea-one-name.md) montre ce qui s’ensuit quand rien ne l’avertit.

</details>

## Laisser les deux idées se rencontrer

Le message indique la place d’un tel code et vous laisse le soin de dire ce qu’il est. Le voici en mots simples : *quand une commande est payée, le panier se vide*.

**Question 6.** Cette phrase appartient-elle à *Basket*, à *Order* ou à aucun des deux ? Ôtez chaque idée tour à tour et voyez si l’autre a encore un sens.

<details><summary>Réponse</summary>

À aucun des deux. *Order* garde un sens dans un magasin où l’on commande par téléphone, sans panier, de même que *Basket* dans un programme qui n’encaisse jamais rien. La phrase dit ce que ce programme fait des deux réunis ; il lui faut donc une place à elle.

</details>

Une telle réaction d’une idée à une autre s’appelle une **synchronisation**<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>. Elle loge dans le dossier que `four-loops.toml` nomme `syncs`, dont le code a le droit d’importer l’une et l’autre. Voici ces trois dossiers de `src/groceries/`, où chaque flèche figure une importation :

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Les dossiers de Basket et d’Order ne peuvent s’importer l’un l’autre. Une synchronisation, paying_empties_it, a son propre dossier et peut importer les deux." src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

D’abord, ne laissez à *Basket* que ce qu’il est seul à savoir : ce qu’il contient. Enregistrez ceci à la place de ce que vous aviez écrit :

`src/groceries/basket/__init__.py` :

```python
"""Basket: what somebody is about to buy, so that they pay for what they see and for nothing else.

`CONCEPT.md`, beside this file, says what that means.
"""

from collections import Counter
from collections.abc import Iterable


class Basket:
    def __init__(self) -> None:
        self._items: Counter[str] = Counter()

    def put(self, items: Iterable[str]) -> None:
        """Puts these items in, beside those that are there."""
        self._items.update(items)

    def take_out(self, item: str) -> None:
        self._items -= Counter([item])

    def shows(self) -> tuple[str, ...]:
        """Every item in the basket, as many times as it is there."""
        return tuple(sorted(self._items.elements()))

    def empty(self) -> None:
        self._items.clear()
```

Puis traduisez la phrase en code, dans un fichier qui tire d’elle son nom :

`src/groceries/syncs/paying_empties_it.py` :

```python
"""When an order is paid, the basket is emptied."""

from datetime import datetime

from groceries.basket import Basket
from groceries.order import Order, Payment


def pay_for(basket: Basket, pence: dict[str, int], now: datetime) -> Order:
    """Places an order for what the basket shows, and pays for it at these prices."""
    order = Order.place(basket.shows(), now)
    order.pay(Payment(sum(pence[item] for item in order.items), now))
    basket.empty()
    return order
```

Obligez l’un et l’autre à tenir parole. Les deux premiers tests reprennent des phrases de votre notice, le troisième, la synchronisation :

`tests/test_basket.py` :

```python
"""The sentences of the entry of *Basket*, and the synchronization with *Order*."""

import unittest
from datetime import UTC, datetime

from groceries.basket import Basket
from groceries.order import Payment
from groceries.syncs.paying_empties_it import pay_for

MONDAY = datetime(2026, 1, 5, 12, tzinfo=UTC)
LAST_WEEK = ("milk", "eggs")


class BasketTest(unittest.TestCase):
    def setUp(self) -> None:
        self.basket = Basket()
        self.basket.put(["milk"])

    def test_last_weeks_items_join_those_that_are_there(self) -> None:
        self.basket.put(LAST_WEEK)
        self.assertEqual(self.basket.shows(), ("eggs", "milk", "milk"))

    def test_an_item_taken_out_is_one_fewer(self) -> None:
        self.basket.put(LAST_WEEK)
        self.basket.take_out("milk")
        self.assertEqual(self.basket.shows(), ("eggs", "milk"))

    def test_when_an_order_is_paid_the_basket_is_emptied(self) -> None:
        self.basket.put(LAST_WEEK)
        order = pay_for(self.basket, {"eggs": 220, "milk": 120}, MONDAY)
        self.assertEqual(order.payment, Payment(460, MONDAY))
        self.assertEqual(order.items, ("eggs", "milk", "milk"), "one pays for what the basket showed")
        self.assertEqual(self.basket.shows(), ())


if __name__ == "__main__":
    unittest.main()
```

Faites récrire à four-loops ce qu’il tire des dossiers et laissez le projet se contrôler lui-même :

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ make check
...
Ran 5 tests in ...

OK
claims: 14 of 14 checks passed
walls: 6 files and 3 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

Le contrôle réussit. Rien ne vous attend non plus, puisque vous avez écrit du code sans changer aucun sens. Chaque idée a désormais une place, une seule, de même que ce qui se passe entre elles. Si vous décidez un jour que le panier doit garder ce dont le magasin manquait, vous saurez quel fichier ouvrir.

## Voir le programme à l’œuvre

Il manque encore au programme de quoi le lancer. La commande que voici remplit un panier, le paie et affiche ce que l’on a payé. Elle n’appartient à aucun concept ; sa place est donc à côté de leurs dossiers, d’où elle a le droit d’importer n’importe lequel d’entre eux :

`src/groceries/__main__.py` :

```python
"""Buys what is named, and last week's shopping again: `python3 -m groceries <item>...`."""

import sys
from datetime import UTC, datetime

from groceries.basket import Basket
from groceries.syncs.paying_empties_it import pay_for

PENCE = {"bread": 140, "eggs": 220, "milk": 120}
LAST_WEEK = ("milk", "eggs")

basket = Basket()
basket.put(sys.argv[1:])
basket.put(LAST_WEEK)
print("In the basket:", *basket.shows())
order = pay_for(basket, PENCE, datetime.now(UTC))
print("Paid for:     ", *order.items)
print(f"Together:      {order.payment.pence}p")
```

Demandez du pain et du lait :

```console
$ PYTHONPATH=src python3 -m groceries bread milk
In the basket: bread eggs milk milk
Paid for:      bread eggs milk milk
Together:      600p
```

Vous payez ce que vous avez vu, comme le promettait la notice de *Basket*, et vous ne payez qu’une fois, comme le promettait celle d’*Order*.

Confiez ensuite votre travail à git :

```console
$ make check
...
walls: 7 files and 5 imports read, 2 files in no concept's folder: src/groceries/__init__.py, src/groceries/__main__.py
passed; nothing awaits the owner
$ git add -A
$ git commit -q -m "Pay for what is in the basket"
$ git status --short
```

Les deux fichiers *in no concept’s folder*, c’est-à-dire hors du dossier de tout concept, sont la commande que vous venez d’écrire et `src/groceries/__init__.py`, fourni avec le projet, qui ne contient que quelques mots. Ce n’est pas une erreur. Le contrôle nomme les fichiers de cette sorte tant qu’ils sont peu nombreux, car l’un d’eux pourrait cacher une idée sans notice ; ces deux-ci n’en cachent aucune.

## Ce que vous savez faire désormais

- Dire ce qu’est une idée d’un programme, dans une notice dont puisse juger quelqu’un qui n’écrit pas de code, et l’accepter ;
- Distinguer une erreur de `four-loops check`, qu’il faut réparer, de ce qui vous attend, dont il faut décider ;
- Lire le message d’une importation qui franchit une cloison et donner à une réaction entre deux idées sa place dans `syncs/` ;
- Dire ce que le contrôle ne voit pas : un second type pour une idée qui en a déjà un, là où rien n’est importé.

## Où aller ensuite

Avant de laisser entrer un agent, ouvrez `AGENTS.md`, dont il vous revient d’écrire les premières lignes. Dites-y en une phrase quel service rend le programme à qui s’en sert. Ôtez-en les lignes qui présentent *Order* comme un exemple, puisque vous l’avez fait vôtre.

- Vous avez écrit *Basket* sans l’aide de personne, d’après ce que vous savez. Pour l’idée suivante, la livraison peut-être, attelez-vous à la tâche avec un agent : [Ajouter un concept à un projet qui en a déjà](../how-to/add-a-concept.md) vous guide d’un bout à l’autre, jusqu’à votre *yes*.
- Pour voir un solveur trouver la lacune d’une phrase, passez à la leçon suivante, [Un projet existant en Rust](an-existing-project-in-rust.md).
- [Comment les parties œuvrent ensemble](../why/how-the-parts-work-together.md) décrit une journée de travail avec un agent et la tâche qui revient à chaque partie de four-loops.

<!-- translates 5685224cbd8ee4c542c26d521c27300513dc25f3 -->
