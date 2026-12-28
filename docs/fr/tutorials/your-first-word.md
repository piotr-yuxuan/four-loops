# Votre premier mot

Dans cette leçon, vous prenez un petit programme où une seule idée a cinq types, vous écrivez ce qu’est cette idée et vous voyez ce que lira chaque agent avant de toucher de nouveau au code. C’est la première des [trois voies](../../../README.fr.md#choisir-votre-voie) qu’offre four-loops, les mots seuls : aucun code ne change de place et il ne faut rien d’autre que le binaire `four-loops`.

Elle demande dix minutes environ. Il vous faut `git` et [`four-loops`](../how-to/install-four-loops.md) ; ni Java, ni Python, ni, pour aujourd’hui, le moindre agent.

```mermaid
flowchart LR
  a["1. Un programme où<br/>une idée a cinq types"] --> b["2. Dire à four-loops<br/>où sont les mots"]
  b --> c["3. Dire ce<br/>qu’est l’idée"] --> d["4. La faire vôtre :<br/><b>accept</b>"]
  d --> e["5. Voir ce que<br/>lisent les agents"] --> f["6. Trouver les autres noms :<br/><b>ask</b>"]
```

Tapez chaque commande qui suit un `$`. Ce qu’elle affiche est montré au-dessous, où `...` tient lieu de ce qui est omis ou qui diffère sur votre machine. Quand un fichier est montré, enregistrez-le en entier, sous le chemin inscrit au-dessus de lui.

## 1. Découvrir le programme

`groceries` fait vos commissions. Trois agents l’écrivirent, à quelques semaines d’intervalle. Créez son dossier :

```console
$ git init -q groceries
$ cd groceries
```

Le premier agent écrivit ceci :

`src/groceries/basket.py` :

```python
"""What somebody is about to buy."""

from dataclasses import dataclass, field


@dataclass
class Basket:
    items: list[str] = field(default_factory=list)
```

Au deuxième, on demanda un bouton qui rachetât les commissions de la semaine passée :

`src/groceries/again.py` :

```python
"""Last week's shopping, bought again."""

from dataclasses import dataclass


@dataclass
class Cart:
    products: list[str]


class CartManager:
    def buy_again(self, last_week: list[str]) -> Cart:
        return Cart(products=list(last_week))
```

Au troisième, on demanda ce qu’il y avait à payer :

`src/groceries/checkout.py` :

```python
"""What there is to pay."""

from dataclasses import dataclass


@dataclass
class CartItemDTO:
    name: str
    pence: int


@dataclass
class TrolleyV2:
    lines: list[CartItemDTO]


def to_pay(trolley: TrolleyV2) -> int:
    return sum(line.pence for line in trolley.lines)
```

```console
$ git add -A
$ git commit -q -m "Do the shopping"
```

**Question 1.** Rien n’est cassé ici. Combien de ces types répondent à la question *que suis-je sur le point d’acheter ?* Et que paierez-vous, le jour où vous mettrez du lait dans votre panier, puis presserez le nouveau bouton ?

<details><summary>Réponse</summary>

Trois d’entre eux : `Basket`, `Cart` et `TrolleyV2`. `CartManager` et `CartItemDTO` vinrent dans leur sillage, de même que `items`, `products` et `lines` pour la même liste.

Le lait est dans le `Basket`, les œufs de la semaine passée sont dans le `Cart`. Vous payez celui des deux que quelqu’un change en `TrolleyV2` et personne n’a décidé lequel. Tous les tests passent, puisque chaque type fait ce que voulait son auteur.

</details>

## 2. Dire à four-loops où sont les mots

Il faut un lieu aux mots du projet. Une seule ligne de réglages le nomme :

`four-loops.toml` :

```toml
concepts = "docs/words"
```

Elle ne nomme rien d’autre : le projet a donc des mots, sans aucune règle sur l’endroit où va son code. Quelqu’un doit répondre des mots. Dites qui, dans le fichier auquel on renvoie les agents :

`docs/words/README.md` :

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

Le temps de cette leçon, vous êtes Ada.

## 3. Dire ce qu’est l’idée

four-loops nomme **concept**<sup>[📚](../lexicon.md#concept "concept")</sup> l’idée et **notice**<sup>[📚](../lexicon.md#notice "entry")</sup> le fichier qui dit ce qu’elle veut dire. Lisez celle-ci en l’enregistrant. Elle ne contient aucun code, ni rien dont seul un programmeur puisse juger :

`docs/words/basket/CONCEPT.md` :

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

- **Le but** (*Purpose*) dit à quoi sert l’idée, à l’intention de qui n’a jamais vu le programme.
- **Le principe de fonctionnement** (*Operational principle*) est une courte histoire où elle fait son office.
- **Les mots à éviter** (*Words to avoid*) sont ceux vers lesquels un agent tendrait la main.

**Question 2.** Quelle phrase de cette notice décide une chose qu’aucun des cinq types ne dit nulle part ?

<details><summary>Réponse</summary>

*When last week’s shopping is bought again, its items join those that are there* : quand on rachète les commissions de la semaine passée, leurs articles rejoignent ceux qui s’y trouvent déjà. Le deuxième agent dut deviner et son `Cart` part de rien. Un autre eût commencé par vider votre panier. La notice est l’endroit où vous le dites avant que quiconque ne devine.

</details>

La notice est écrite, mais elle n’est pas encore vôtre : four-loops ne peut savoir que c’est vous qui l’avez écrite.

## 4. La faire vôtre

`four-loops accept` vous montre le texte entier, puis attend devant un `>`. En tapant `yes`, vous dites que ces phrases sont bien ce que vous voulez dire. Les mots qui suivent le *yes* sont conservés avec lui :

```console
$ four-loops accept

Basket, in docs/words/basket/ (1 of 1)
...
> yes, there is one basket
Accepted: Basket.
...
```

Gardez-la dans git, avec ce qui a été écrit en même temps qu’elle :

```console
$ git add -A
$ git commit -q -m "Say what a basket is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

C’est la dernière ligne qu’il faut regarder. *Claims*, les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, et *walls*, les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, relèvent des deux autres voies et ce projet n’a ni les unes ni les autres.

**Question 3.** Le mois prochain, un agent change *its items join those that are there* en *they take the place of those that are there* (ils prennent la place de ceux qui s’y trouvent) et valide ce changement avec un message fort clair. Par quoi en serez-vous averti ?

<details><summary>Réponse</summary>

Par `four-loops check`, dès sa prochaine exécution. Votre acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> conserve une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> du texte auquel vous avez dit oui, de sorte que tout autre texte paraît comme `Basket changed since` (Basket a changé depuis), suivi de ce jour-là, et vous attend. Le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> n’en passe pas moins, puisque vous seul pouvez dire si le changement est bon. [Pourquoi vous seul acceptez un sens](../why/why-only-you-accept.md) raconte le reste.

</details>

## 5. Voir ce que lisent les agents

Votre oui a aussi écrit une ligne dans `AGENTS.md`, le fichier que lisent les agents en commençant :

```console
$ grep "Basket" AGENTS.md
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done by it alone: deciding what somebody is about to pay for.
```

Au-dessus de cette ligne se tiennent quelques règles, les mêmes dans tout projet qui prend les mots seuls. Peut-être l’une d’elles eût-elle arrêté le deuxième agent ainsi que le troisième :

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

Nul ne modifie à la main cette page des mots : elle est écrite d’après les notices et le contrôle dit quand elle n’est plus à jour.

Là où un `CLAUDE.md`, un `.claude/CLAUDE.md` ou un `CLAUDE.local.md` se trouve dans le projet ou dans un dossier qui le contient, Claude Code lit celui-là et non `AGENTS.md`, à moins qu’une de ses lignes ne dise `@AGENTS.md`. `groceries` n’en a aucun à lui.

## 6. Trouver les autres noms

Les mots sont justes, le code ne l’est pas encore. Demandez où il dit encore les autres :

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/again.py:7: Cart (class)
src/groceries/again.py:11: CartManager (class)
src/groceries/checkout.py:7: CartItemDTO (class)
$ four-loops ask trolley
*Basket* (docs/words/basket/) avoids *trolley*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
names that hold it (methods and constants are not read):
src/groceries/checkout.py:13: TrolleyV2 (class)
```

La réponse donne le sens, puis chaque endroit du code où un nom contient le mot. Un agent peut demander la même chose avant de nommer quoi que ce soit.

**Question 4.** Vous pourriez renommer `Cart` et `TrolleyV2` en `Basket`, chacun dans son fichier. Pourquoi cela ne suffirait-il pas ?

<details><summary>Réponse</summary>

Il resterait trois types pour une seule idée, désormais sous un seul nom, ce qui se voit moins bien. Le bouton et la caisse doivent se servir du `Basket` qui est là.

</details>

Quatre des cinq types s’en vont donc. Le bouton met dans le panier les articles de la semaine passée, comme le dit la notice :

`src/groceries/again.py` :

```python
"""Last week's shopping, bought again."""

from groceries.basket import Basket


def buy_again(basket: Basket, last_week: list[str]) -> None:
    basket.items.extend(last_week)
```

Et la caisse additionne ce qu’il contient :

`src/groceries/checkout.py` :

```python
"""What there is to pay."""

from groceries.basket import Basket


def to_pay(basket: Basket, pence: dict[str, int]) -> int:
    return sum(pence[item] for item in basket.items)
```

```console
$ four-loops ask cart
*Basket* (docs/words/basket/) avoids *cart*, says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else
$ git commit -q -a -m "Buy and pay for what is in the basket"
```

Plus aucun nom ne contient ce mot. Vous payez désormais le lait et les œufs, qui sont tous deux dans le panier que montre votre écran.

## Ce que vous savez faire désormais

- **Donner à n’importe quel projet son premier mot** : une ligne de réglages, une notice, votre oui.
- **Lire ce que lisent vos agents** et trouver où le code dit autre chose.
- **Tout retirer** : `four-loops.toml`, `docs/words/`, `.four-loops/`, la page qui est dans `AGENTS.md`, d’un repère<sup>[📚](../lexicon.md#repère "marker")</sup> à l’autre, et le journal<sup>[📚](../lexicon.md#journal "journal")</sup>, `.git/four-loops/`. Rien d’autre n’a été écrit.

Dans un projet à vous, prenez le seul mot sur lequel vos agents se trompent aujourd’hui, sans aller au-delà. Ensuite :

- [Prendre les mots seuls](../how-to/take-the-words-alone.md) dit comment les garder pour vous, hors de git, quand le projet appartient aussi à d’autres.
- [Un nouveau projet en Python](a-new-project-in-python.md) passe à la deuxième voie, où chaque idée a aussi une seule place dans le code.
- [Ce qu’il apporte](../why/what-it-brings.md) dit ce qui fut mesuré de tout cela.

<!-- translates eb458161f6b8afadf462fd710cf2d5b1de2d56bd -->
