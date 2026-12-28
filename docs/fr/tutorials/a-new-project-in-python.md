# Un nouveau projet en Python

Au terme de cette leçon, vous saurez dire en mots simples ce qu’est une idée de votre programme, faire lire ces mots à chaque agent avant qu’il n’écrive et dire à quel endroit revient un morceau de code quand deux idées se rencontrent. Vous l’apprenez sur un petit programme qui fait les commissions : vous l’écrivez vous-même, vous vous heurtez à la cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> qui sépare ses deux idées et vous les joignez au bon endroit.

four-loops conserve un court texte pour chaque idée d’un programme, que les agents lisent avant d’écrire. Il offre [trois voies](../../../README.fr.md#choisir-votre-voie), dont chacune contient la précédente :

- **Les mots** : les textes seuls. [Votre premier mot](your-first-word.md) enseigne cette voie ; c’est la leçon la plus courte.
- **Les mots et les cloisons** : chaque idée a aussi son dossier et le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> trouve toute importation qui mène de l’un dans un autre. **Cette leçon enseigne cette voie.**
- **Les mots, les cloisons et les assertions**<sup>[📚](../lexicon.md#assertion "claim")</sup> : un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> s’efforce en outre de mettre en défaut quelques phrases des textes. [Un projet existant en Rust](an-existing-project-in-rust.md) l’enseigne.

Cette leçon demande une demi-heure environ. Il vous faut `git`, `make`, Python 3.11 ou plus récent et `four-loops`, avec son Java et son Alloy ([Installer four-loops](../how-to/install-four-loops.md)). Les cloisons se passent de ces deux derniers, mais l’exemple fourni avec un nouveau projet a des assertions et le premier contrôle ci-dessous ne passe pas sans eux. Il ne vous faut aujourd’hui aucun agent, ni aucune connaissance de four-loops.

Voici le chemin :

```mermaid
flowchart LR
  accept["Accepter l’idée<br/>fournie avec<br/>le projet"] --> write["Écrire le texte<br/>d’une seconde idée"]
  write --> cross["Écrire son code :<br/>le contrôle échoue"]
  cross --> join["Joindre les idées :<br/>le contrôle passe"]
  join --> run["Lancer le<br/>programme"]
```

Tapez chaque commande qui suit un `$`. Ce qu’elle affiche est montré au-dessous, où `...` tient lieu de ce qui est omis ou qui diffère sur votre machine. Quand un fichier est montré, enregistrez-le en entier, sous le chemin inscrit au-dessus de lui. Six questions jalonnent le chemin : répondez à chacune par vous-même avant d’en ouvrir la réponse, car l’étape suivante repose sur elle.

## Commencer le projet

Créez un dossier qui contienne un dépôt git, allez-y et demandez à four-loops un projet en Python :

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

Il nomme chaque fichier qu’il a créé. Trois endroits importent aujourd’hui :

- `src/groceries/` est le programme, avec un dossier pour chacune de ses idées. Il n’y en a qu’une pour l’instant, `order/`.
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

Les tests se sont exécutés d’abord, puis `four-loops check`. Celui-ci a réussi et dit qu’une chose attend le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. Le propriétaire, c’est vous. Les *claims*, ou assertions, sont les phrases qu’un solveur s’est efforcé de mettre en défaut : elles seront pour [un autre jour](../why/what-a-claim-is-worth.md). Les *walls*, ou cloisons, se dressent entre les idées et vous vous heurterez plus bas à l’une d’elles.

Gardez ce commencement dans git :

```console
$ git add -A
$ git commit -q -m "Begin the project"
```

## Lire une idée et la faire vôtre

Ce qui vous attend est *Order*, la commande que l’on passe et que l’on paie : c’est l’idée fournie avec le projet. four-loops nomme **concept**<sup>[📚](../lexicon.md#concept "concept")</sup> une telle idée et **notice**<sup>[📚](../lexicon.md#notice "entry")</sup> le fichier qui dit ce qu’elle veut dire. Lisez celle-ci d’un bout à l’autre :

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

Elle ne contient aucun code, ni rien dont seul un programmeur puisse juger. Le but (*Purpose*) dit à quoi sert *Order*. Le *principe de fonctionnement* (*Operational principle*) est une courte histoire où il fait son office. La dernière section dit ce qu’aucune autre partie du programme n’a le droit de faire : décider si une commande est payée.

**Question 1.** On demande à un agent de montrer ce que coûtèrent les dernières commissions. Il s’apprête à écrire une fonction `purchase_status`, qui renvoie `"paid"`, `"pending"` ou `"partly paid"`. Quelles lignes de cette notice s’y opposent ?

<details><summary>Réponse</summary>

Trois d’entre elles.

- **Le nom** : *purchase: say order* (au lieu de *purchase*, l’achat, dites *order*) et *status: say payment* (au lieu de *status*, le statut, dites *payment*).
- **Les réponses** : une commande est payée, *once*, une seule fois, ou elle attend de l’être. Il n’existe pas de *partly paid*, de commande payée en partie.
- **L’endroit** : *Deciding whether an order is paid* (décider si une commande est payée) se fait dans *Order* et nulle part ailleurs, de sorte qu’une fonction placée ailleurs peut demander à une commande son paiement, mais non inventer une réponse de son cru.

Si vous voulez des commandes qui se paient en deux fois, c’est la notice qui doit changer d’abord ; à vous d’en décider.

</details>

Est-ce là une idée dont votre programme ait besoin ? Oui. Faire vos commissions, c’est passer une commande et la payer ; vous voudrez ensuite savoir ce que vous avez payé. Faites donc cette idée vôtre, par `four-loops accept`.

Cela remplit l’écran et ce qui paraît d’abord n’est pas ce que vous venez de lire. Deux fichiers sont montrés. Le premier, `CONCEPT.als`, contient les assertions, à l’intention du solveur : vous n’avez pas à les lire. Le second est la notice même. Ce qu’a trouvé le solveur est inscrit au-dessus des deux, *its claims hold* (ses assertions tiennent), avec le nombre des phrases qu’elles citent. Les autres phrases, personne ne les a éprouvées : c’est à vous d’en juger.

Puis four-loops attend devant un `>`. En tapant `yes`, vous dites que les phrases de la notice sont bien ce que vous voulez dire :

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

La dernière ligne affichée est une commande qui garde votre acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> dans git. Vous pouvez la coller. Rien d’autre n’a changé depuis votre dernier commit, de sorte que ceci fait de même, en plus court :

```console
$ git add -A
$ git commit -q -m "Accept Order"
```

Désormais, *Order* veut dire ce que vous avez accepté. Chaque texte d’un projet suit le même chemin :

```mermaid
stateDiagram-v2
  direction LR
  state "Il vous attend" as awaits
  state "Il est accepté" as accepted
  [*] --> awaits: vous ou un agent<br/>écrivez un texte
  awaits --> accepted: vous le lisez<br/>et tapez yes
  accepted --> awaits: un mot change, ou un agent<br/>propose un autre texte
```

`check` passe dans les deux états, puisque ce qui vous attend est une décision et non une faute. Un agent fait ses propositions dans un fichier placé à côté de la notice, `CONCEPT.proposed.md`, et ce que vous avez accepté vaut jusqu’à ce que vous ayez tapé un nouveau `yes`. La raison pour laquelle aucun agent n’a le droit de le taper à votre place est donnée dans [Pourquoi vous seul acceptez un sens](../why/why-only-you-accept.md).

## Écrire une idée à vous

Le programme a une seconde idée et, celle-là, personne ne l’a écrite pour vous : ce que vous êtes sur le point d’acheter. Dans les programmes de la plupart des magasins, elle répond à cinq noms. Écrivez sa notice à la main, dans un nouveau dossier, afin qu’ici elle n’en ait qu’un, *Basket*, le panier. Les titres sont ceux que vous venez de lire.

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

**Question 2.** Votre panier contient du lait ; vos commissions de la semaine passée étaient du lait et des œufs. Vous les rachetez. D’après votre notice, que montre le panier et que payez-vous ?

<details><summary>Réponse</summary>

Deux cartons de lait et les œufs : les articles de la semaine passée *join those that are there*, rejoignent ceux qui s’y trouvent. Vous payez cela et rien d’autre, puisque ce que montre le panier est ce que vous payez. Si le second carton est de trop, vous le voyez et vous l’en retirez.

Sans cela, un agent aurait deviné chacun de ces points. Les tests que vous écrirez plus bas obligent le programme à s’y tenir.

</details>

Donnez maintenant le nouveau mot aux agents. `four-loops page` ajoute pour lui une ligne à `AGENTS.md` et place à côté de la notice un fichier qui l’apporte tout entière à n’importe quel agent qui ouvre ce dossier.

```console
$ four-loops page
written: AGENTS.md
written: src/groceries/basket/CLAUDE.md
This is made from the entries: commit it. What you wrote around it in `AGENTS.md` or in a `CLAUDE.md` stays.
$ grep "Basket" AGENTS.md
- **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
```

Tout agent qui commence ici lit cette ligne avant d’écrire.

**Question 3.** Vous avez écrit vous-même chaque mot de cette notice. Quand vous lancez de nouveau le contrôle, quelque chose vous attend-il ?

<details><summary>Réponse</summary>

Oui, *Basket*. four-loops trouve un texte dans un fichier et ne peut savoir qui l’a écrit : vous, un agent ou un collègue. Un texte est vôtre une fois que vous l’avez accepté, quel qu’en soit l’auteur.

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

Les mots qui suivent votre *yes* sont conservés avec lui, pour le jour où vous vous demanderez pourquoi. Votre programme a désormais deux idées, chacune dans un fichier qui se lit en une minute ; la seconde n’a pas encore de code.

## Écrire le code et se heurter à une cloison

À partir d’ici, c’est un agent qui ferait le travail. Jouez aujourd’hui son rôle vous-même, pour voir ce qu’il rencontrera. On vous demande de *permettre à quelqu’un de payer ses commissions*. Votre première pensée est un nouveau type, `CheckoutCart`, flanqué peut-être d’un `TransactionManager`. Mais vous avez lu `AGENTS.md` : on dit ici *basket* et *payment* ; c’est *Order* qui décide ce qui est payé. Vous faites donc venir l’`Order` et le `Payment` d’*Order* là où vous écrivez :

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

C’est soigné et cela marcherait.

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

Deux importations, une seule faute. Entre deux concepts quelconques se dresse une **cloison** : le code de l’un n’importe jamais celui de l’autre. Avec cette seule ligne, personne ne pourrait plus lire, éprouver ni changer *Basket* sans *Order*.

La note au-dessus de l’erreur est affaire d’intendance et ne fait rien échouer. Le dossier contient désormais du code, ce dont doit tenir compte un fichier que four-loops écrit pour un autre outil : vous en laisserez le soin à `four-loops page` dans un instant.

**Question 5.** Supposez que vous ayez suivi votre première pensée et écrit un `CheckoutCart` et un `TransactionManager` dans `basket/`, sans rien importer. Qu’aurait dit le contrôle ?

<details><summary>Réponse</summary>

Rien : il aurait réussi. Aucune importation ne franchit la cloison, il n’y a donc rien qu’il puisse voir ; le programme répondrait pourtant à deux questions, *que suis-je sur le point d’acheter ?* et *qu’ai-je payé ?*, en deux endroits chacune.

Contre cela, vous avez les mots. Un agent lit d’abord dans `AGENTS.md` les lignes de *Basket* et d’*Order* et, dans Claude Code, reçoit un rappel quand il ajoute un type dont le nom contient *cart* ou *transaction*. L’un et l’autre le lui disent, ni l’un ni l’autre ne l’arrête. [Une idée, un nom](../why/one-idea-one-name.md) montre ce qui s’ensuit quand rien n’est dit.

</details>

## Laisser les deux idées se rencontrer

Le message dit à quel endroit revient un tel code et vous laisse le soin de dire ce qu’il est. En mots simples, le voici : *quand une commande est payée, le panier est vidé*.

**Question 6.** Cette phrase fait-elle partie de *Basket*, d’*Order* ou d’aucun des deux ? Ôtez chaque idée tour à tour et voyez si l’autre a encore un sens.

<details><summary>Réponse</summary>

D’aucun des deux. *Order* a un sens dans un magasin où l’on commande par téléphone, sans panier, de même que *Basket* dans un programme qui n’encaisse jamais rien. La phrase est ce que ce programme fait des deux réunis ; il lui faut donc un endroit à elle.

</details>

Une telle réaction d’une idée à une autre est une **synchronisation**<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>. Elle loge dans le dossier que `four-loops.toml` nomme `syncs`, dont le code a le droit d’importer l’une et l’autre. Voici les trois endroits sous `src/groceries/`, où chaque flèche est une importation :

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Les dossiers de Basket et d’Order ne peuvent s’importer l’un l’autre. Une synchronisation, paying_empties_it, se trouve dans un dossier à elle et peut importer les deux." src="../diagrams/a-wall-and-its-door-light.svg">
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

Puis écrivez la phrase sous forme de code, dans un fichier qui tire d’elle son nom :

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

Faites tenir parole à l’un et à l’autre. Les deux premiers de ces tests sont des phrases de votre notice, le troisième est la synchronisation :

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

Le contrôle passe. Rien ne vous attend non plus, puisque vous avez écrit du code sans changer aucun sens. Chaque idée a désormais une place, une seule, de même que ce qui se passe entre elles. Si vous décidez un jour que le panier doit garder ce dont le magasin manquait, vous savez quel fichier ouvrir.

## Voir le programme à l’œuvre

Il manque encore au programme de quoi le lancer. La commande que voici remplit un panier, le paie et affiche ce qui a été payé. Elle n’appartient à aucun concept ; elle se tient donc à côté de leurs dossiers, d’où elle a le droit d’importer n’importe lequel d’entre eux :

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

Gardez ensuite votre travail :

```console
$ make check
...
walls: 7 files and 5 imports read, 2 files in no concept's folder: src/groceries/__init__.py, src/groceries/__main__.py
passed; nothing awaits the owner
$ git add -A
$ git commit -q -m "Pay for what is in the basket"
$ git status --short
```

Les deux fichiers *in no concept’s folder*, c’est-à-dire dans le dossier d’aucun concept, sont la commande que vous venez d’écrire et `src/groceries/__init__.py`, fourni avec le projet, qui ne contient que quelques mots. Ce n’est pas une erreur. Le contrôle nomme de tels fichiers, tant qu’ils sont peu nombreux, parce qu’une idée sans notice pourrait se cacher dans l’un d’eux ; ceux-ci n’en cachent aucune.

## Ce que vous savez faire désormais

- Dire ce qu’est une idée d’un programme, dans une notice dont puisse juger quelqu’un qui n’écrit pas de code, et l’accepter ;
- Distinguer une erreur de `four-loops check`, qui est à réparer, de ce qui vous attend, qui est à décider ;
- Lire le message d’une importation qui franchit une cloison et donner à une réaction entre deux idées sa place dans `syncs/` ;
- Dire ce que le contrôle ne voit pas : un second type pour une idée qui en a déjà un, là où rien n’est importé.

## Où aller ensuite

Avant de laisser entrer un agent, ouvrez `AGENTS.md`, dont les premières lignes sont à écrire par vous. Dites-y en une phrase ce que le programme fait pour quelqu’un. Ôtez-en les lignes qui présentent *Order* comme un exemple, puisque vous l’avez fait vôtre.

- Vous avez écrit *Basket* seul, d’après ce que vous savez. Pour l’idée qui vient ensuite, la livraison peut-être, asseyez-vous avec un agent : [Ajouter un concept à un projet qui en a déjà](../how-to/add-a-concept.md) vous guide d’un bout à l’autre, jusqu’à votre *yes*.
- Pour voir un solveur trouver la lacune d’une phrase, prenez la leçon suivante, [Un projet existant en Rust](an-existing-project-in-rust.md).
- [Comment les parties œuvrent ensemble](../why/how-the-parts-work-together.md) raconte ce qui se passe dans une journée de travail avec un agent et quelle partie de four-loops fait quoi.

<!-- translates 5685224cbd8ee4c542c26d521c27300513dc25f3 -->
