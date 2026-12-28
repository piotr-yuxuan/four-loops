# Votre premier mot

Dans cette leçon, vous partez d’un petit programme où une seule idée a cinq types, vous écrivez ce qu’est cette idée et vous voyez ce que lira chaque agent avant de toucher de nouveau au code. C’est la première des [trois voies](../../../README.fr.md#choisir-votre-voie) qu’offre four-loops, les mots seuls : le code ne change pas de place et le binaire `four-loops` suffit.

Comptez dix minutes environ. Munissez-vous de `git` et de [`four-loops`](../how-to/install-four-loops.md) ; il ne vous faut ni Java, ni Python, ni, pour aujourd’hui, le moindre agent.

```mermaid
flowchart LR
  a["1. Un programme où<br/>une idée a cinq types"] --> b["2. Dire à four-loops<br/>où sont les mots"]
  b --> c["3. Dire ce<br/>qu’est l’idée"] --> d["4. La faire vôtre :<br/><b>accept</b>"]
  d --> e["5. Voir ce que<br/>lisent les agents"] --> f["6. Trouver les autres noms :<br/><b>ask</b>"]
```

Tapez chaque commande qui suit un `$`. Ce qu’elle affiche figure au-dessous, où `...` tient lieu de ce que l’on omet ou qui diffère sur votre machine. Quand la page donne un fichier, enregistrez-le en entier, sous le chemin inscrit au-dessus.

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

**Question 1.** Ici, tout fonctionne. Combien de ces types répondent à la question *que suis-je sur le point d’acheter ?* Et le jour où vous mettrez du lait dans votre panier, puis presserez le nouveau bouton, que paierez-vous ?

<details><summary>Réponse</summary>

Trois : `Basket`, `Cart` et `TrolleyV2`. `CartManager` et `CartItemDTO` vinrent dans leur sillage, de même que `items`, `products` et `lines` pour la même liste.

Le lait est dans le `Basket`, les œufs de la semaine passée sont dans le `Cart`. Vous paierez celui des deux que l’on changera en `TrolleyV2`, sans que personne ait décidé lequel. Tous les tests réussissent, puisque chaque type fait ce que voulait son auteur.

</details>

## 2. Dire à four-loops où sont les mots

Il faut bien loger quelque part les mots du projet. Une seule ligne de réglages dit où :

`four-loops.toml` :

```toml
concepts = "docs/words"
```

Elle ne dit rien d’autre : le projet a donc des mots, mais aucune règle sur la place de son code. De ces mots, quelqu’un doit répondre. Dites qui, dans le fichier auquel on renvoie les agents :

`docs/words/README.md` :

```markdown
# The words of groceries

Each folder here holds the entry of one word. Ada answers for them: ask her before you change one.
```

Le temps de cette leçon, vous êtes Ada.

## 3. Dire ce qu’est l’idée

four-loops appelle l’idée un **concept**<sup>[📚](../lexicon.md#concept "concept")</sup> et le fichier qui en dit le sens, une **notice**<sup>[📚](../lexicon.md#notice "entry")</sup>. Lisez celle-ci en l’enregistrant. Elle ne contient ni code, ni rien dont seul un programmeur puisse juger :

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
- **Le principe de fonctionnement** (*Operational principle*) est un bref récit où on la voit à l’œuvre.
- **Les mots à éviter** (*Words to avoid*) sont ceux qui viendraient d’eux-mêmes à un agent.

**Question 2.** Quelle phrase de cette notice décide d’un point dont aucun des cinq types ne dit mot ?

<details><summary>Réponse</summary>

*When last week’s shopping is bought again, its items join those that are there* : quand on rachète les commissions de la semaine passée, leurs articles rejoignent ceux qui s’y trouvent déjà. Le deuxième agent en fut réduit à deviner et son `Cart` part de rien. Un autre eût commencé par vider votre panier. C’est dans la notice que vous le dites, avant que quiconque n’ait à deviner.

</details>

La notice est écrite, mais elle n’est pas encore vôtre : four-loops ne peut savoir que c’est vous qui l’avez écrite.

## 4. La faire vôtre

`four-loops accept` vous montre le texte entier, puis attend devant un `>`. En tapant `yes`, vous dites que ces phrases rendent bien votre pensée. Ce que vous ajoutez après le *yes* est conservé avec lui :

```console
$ four-loops accept

Basket, in docs/words/basket/ (1 of 1)
...
> yes, there is one basket
Accepted: Basket.
...
```

Confiez la notice à git, avec tout ce qui l’accompagne :

```console
$ git add -A
$ git commit -q -m "Say what a basket is"
$ four-loops check
claims: none
walls: none, since four-loops.toml names no folder for them
passed; nothing awaits the owner
```

C’est la dernière ligne qu’il faut regarder. *Claims*, les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, et *walls*, les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup>, relèvent des deux autres voies et ce projet n’a ni les unes ni les autres.

**Question 3.** Le mois prochain, un agent change *its items join those that are there* en *they take the place of those that are there* (ils prennent la place de ceux qui s’y trouvent) et valide ce changement avec un message fort clair. Comment l’apprendrez-vous ?

<details><summary>Réponse</summary>

Par `four-loops check`, dès sa prochaine exécution. Votre acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> conserve l’empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> du texte auquel vous avez acquiescé, de sorte que tout autre paraît sous la mention `Basket changed since` (Basket a changé depuis), suivie de la date de ce jour-là, et vous attend. Le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> n’en passe pas moins, puisque vous seul pouvez dire si le changement est bon. [Pourquoi vous seul acceptez un sens](../why/why-only-you-accept.md) en dit davantage.

</details>

## 5. Voir ce que lisent les agents

En acquiesçant, vous avez aussi fait inscrire une ligne dans `AGENTS.md`, le fichier que lisent les agents en commençant :

```console
$ grep "Basket" AGENTS.md
- **Basket** (`docs/words/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done by it alone: deciding what somebody is about to pay for.
```

Au-dessus de cette ligne figurent quelques règles, les mêmes dans tout projet qui s’en tient aux mots seuls. L’une d’elles eût peut-être arrêté le deuxième agent, ainsi que le troisième :

```console
$ grep "Before you add" AGENTS.md
- Before you add a type or a function, look for the one that already holds the idea, and extend it.
```

On ne modifie pas à la main cette page des mots : four-loops l’écrit d’après les notices et le contrôle avertit quand elle n’est plus à jour.

Si le projet, ou un dossier qui le contient, renferme un `CLAUDE.md`, un `.claude/CLAUDE.md` ou un `CLAUDE.local.md`, c’est ce fichier que lit Claude Code et non `AGENTS.md`, à moins qu’on n’y trouve la ligne `@AGENTS.md`. `groceries` n’en a aucun en propre.

## 6. Trouver les autres noms

Les mots sont justes, le code ne l’est pas encore. Demandez où il emploie encore les autres :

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

La réponse donne le sens, puis chaque endroit du code où un nom contient le mot. Un agent peut en demander autant avant de nommer quoi que ce soit.

**Question 4.** Vous pourriez renommer `Cart` et `TrolleyV2` en `Basket`, chacun dans son fichier. Pourquoi cela ne suffirait-il pas ?

<details><summary>Réponse</summary>

Il resterait trois types pour une seule idée, désormais sous un seul nom, ce qui se voit moins bien. Le bouton et la caisse doivent se servir du `Basket` qui existe déjà.

</details>

Quatre des cinq types disparaissent donc. Le bouton met dans le panier les articles de la semaine passée, comme le dit la notice :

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

Plus aucun nom ne contient ce mot. Vous payez désormais le lait et les œufs, qui figurent tous deux dans le panier affiché à votre écran.

## Ce que vous savez faire désormais

- **Donner à n’importe quel projet son premier mot** : une ligne de réglages, une notice, votre assentiment.
- **Lire ce que lisent vos agents** et trouver où le code dit autre chose.
- **Tout retirer** : `four-loops.toml`, `docs/words/`, `.four-loops/`, la page qui est dans `AGENTS.md`, d’un repère<sup>[📚](../lexicon.md#repère "marker")</sup> à l’autre, et le journal<sup>[📚](../lexicon.md#journal "journal")</sup>, `.git/four-loops/`. Rien d’autre n’a été écrit.

Dans l’un de vos projets, prenez le mot sur lequel vos agents se trompent aujourd’hui et tenez-vous-en là. Ensuite :

- [Prendre les mots seuls](../how-to/take-the-words-alone.md) dit comment les garder pour vous, hors de git, quand le projet appartient aussi à d’autres.
- [Un nouveau projet en Python](a-new-project-in-python.md) passe à la deuxième voie, où chaque idée a aussi sa place dans le code, et une seule.
- [Ce qu’il apporte](../why/what-it-brings.md) dit ce que l’on a mesuré de tout cela.

<!-- translates eb458161f6b8afadf462fd710cf2d5b1de2d56bd -->
