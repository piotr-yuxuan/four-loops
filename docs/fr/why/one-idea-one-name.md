# Une idée, un nom

**Un agent peut écrire un second type pour une idée que votre programme possède déjà, sans que rien dans le code dise que les deux ne font qu’un.** four-loops vous fait d’abord consigner l’idée, en quelques lignes de Markdown ordinaire. Cette page montre, sur une petite modification, ce qui tourne mal quand on s’en dispense, pourquoi les remèdes habituels viennent trop tard et ce qui change quand on s’y astreint.

## Une modification

Un petit programme en Python fait vos commissions. Ce que vous êtes sur le point d’acheter y a sa place, un `Basket` (le panier), dont l’écran montre le contenu :

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

Quelques semaines plus tard, vous demandez à un agent : *Je voudrais pouvoir racheter les commissions de la semaine passée.* Il ouvre `src/groceries/order/`, où se rangent les commandes passées, n’y trouve aucun type qui contienne des achats à faire et en écrit un, avec ce qu’il faut pour s’en servir :

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

Le code est soigné, ses tests réussissent et voilà un bouton qui fait ce que vous aviez demandé. Vous fusionnez.

## Ce que dit maintenant le programme

Le lundi, vous mettez du lait dans le panier. Le mardi, vous pressez le nouveau bouton et passez à la caisse :

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="Le lundi, vous mettez du lait dans le panier ; le mardi, vous rachetez les commissions de la semaine passée. À la caisse, on demande ce que vous allez payer : Basket répond du lait ; Cart, que le nouveau bouton a rempli, répond des œufs et du pain. Le mois suivant, ils sont davantage : Trolley, BasketV2, CartManager, CartItemDTO, ShoppingBagService." src="../diagrams/two-answers-light.svg">
</picture>

L’écran montre le `Basket`, avec du lait. Le bouton paie le `Cart`, avec des œufs et du pain.

- **Les deux réponses se contredisent au plus mauvais endroit.** Vous payez ce que vous n’avez pas vu et nul ne saurait dire, à lire le code, si les deux types diffèrent à dessein ou si l’auteur du second ignorait l’existence du premier.

- **Rien ne vous a averti** : chaque type fait exactement ce que disent ses tests.

## Comment le mal se propage

- **L’agent suivant copie.** Il cherche comment ce programme représente ce que l’on achète et trouve deux manières. Dans une expérience, quand un fichier sur trois s’écartait de ce qu’un modèle aurait écrit de lui-même, 21 % du code nouveau s’en écartait aussi ; avec deux fichiers sur trois, 49 % ; avec les trois, 96 % ([Zhu et autres](https://arxiv.org/abs/2610.38244), prépublication).

- **Les noms s’accumulent.** Chacun de ceux-ci était raisonnable le jour où il fut écrit :

  | On demandait | Un agent écrivit |
  |---|---|
  | une page d’offres | `Trolley`, dans `offers/` |
  | un emballage de cadeau | `BasketV2`, à côté de `Basket`, pour n’y rien casser |
  | une application pour le téléphone | `CartItemDTO` et `CartResponse`, dans `api/` |
  | un bon d’achat à la caisse | `CheckoutCart`, avec un `CartTransactionManager` |
  | un panier que deux personnes partagent | `ShoppingBagService`, avec son propre `BagState` |

- **Un changement peut n’atteindre qu’un seul de ces endroits.** Vous demandez que nul ne puisse commander plus de dix exemplaires d’un même produit. Un agent trouve l’un de ces types, le change et vous annonce, sans mentir, que c’est chose faite.

- **Un mot prend plusieurs sens.** Un *article* est à présent une ligne du panier, un produit en rayon et une ligne du ticket. Demandez que l’on trie les articles : un agent peut vous entendre de trois façons.

- **Vous perdez la maîtrise de votre propre programme.** Vous avez fusionné un à un ces changements, tous raisonnables. Pourtant, pour dire ce que quelqu’un est sur le point de payer, il vous faut désormais en lire le code.

L’exemple est inventé, non le défaut : dans un projet réel de vingt-sept jours, des agents en vinrent à écrire huit types nommés `Outcome`, dans huit modules.

## Pourquoi l’agent l’a fait

- **Ce n’était pas négligence.** Il a lu votre demande, qui parle des commissions de la semaine passée, et le dossier des commandes passées, qui ne dit rien des paniers. Il a écrit ce que l’une et l’autre lecture lui suggéraient.

- **Il lui manquait une phrase** : *dans ce programme, ce que quelqu’un est sur le point d’acheter se trouve en un seul endroit, que voici.*

- **Il ne pouvait pas davantage s’en souvenir.** Quelqu’un qui aurait travaillé au programme au printemps l’aurait peut-être pu. Un agent commence chaque session sans cette mémoire.

## Pourquoi les remèdes habituels viennent trop tard

| Remède | Ce qu’il voit | Ce qui lui échappe ici |
|---|---|---|
| Les tests | le code fait ce que voulait son auteur | `Cart` le fait |
| Un détecteur de copies | les textes et les structures qui se répètent | `Basket` et `Cart` n’ont en commun ni nom, ni champ, ni ligne |
| Une relecture du changement | un nouveau type bien tourné | le type qu’il répète ne figure pas dans le changement |
| Un changement de nom | les noms | `BasketAgain` n’en reste pas moins un second type |

Tous quatre regardent le code ; or ce qui manque n’est pas dans le code.

## Ce que l’on écrit d’abord

Chaque idée reçoit une *notice*<sup>[📚](../lexicon.md#notice "entry")</sup> : un seul fichier, `CONCEPT.md`, à côté du code de l’idée ou, quand il ne vous appartient pas d’ordonner ce code, dans un dossier réservé aux mots. Voici un extrait de celle de *Basket* ([le format entier](../reference/entry.md)), suivi de ce à quoi chaque partie répond dans ce qui précède :

```markdown
# Basket

## Purpose
Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle
After somebody puts items in the basket, it shows them all until it is emptied, and what it shows is what they
pay for. When last week's shopping is bought again, its items join those that are there.

## Words to avoid
- cart: say basket
- trolley: say basket
- bag: say basket

## Done here and nowhere else
Deciding what somebody is about to pay for.
```

- **Le but** (*Purpose*) s’adresse à l’agent à qui l’on vient de demander une nouvelle façon d’acheter.
- **Le principe de fonctionnement** (*Operational principle*), bref récit où l’on voit l’idée à l’œuvre, dit ce que devient le lait.
- **Les mots à éviter** (*Words to avoid*) sont ceux dont les agents allaient se servir.
- **La dernière ligne** dit où se prend la décision.

four-loops nomme **concept**<sup>[📚](../lexicon.md#concept "concept")</sup> une telle idée, d’après [Daniel Jackson](concept-design.md) : un but, auquel concourent ce que le programme garde en mémoire et quelques actions. *Basket* en est un, puisque le programme s’en sert pour vous rendre un service. Un article n’en est pas un : il fait partie de ce que garde un panier.

## La même modification, avec la notice

```mermaid
sequenceDiagram
  actor You as Vous
  participant Agent
  participant Page as La page dans AGENTS.md
  participant Code
  Agent->>Page: la lit au début de la session
  Page-->>Agent: Basket contient ce que l’on est sur le point d’acheter. À éviter : cart
  You->>Agent: veut pouvoir racheter les commissions de la semaine passée
  Agent->>Code: met dans le panier les articles de la semaine passée
  Code-->>You: lait, œufs, pain : à l’écran comme sur la note
```

Aucun type ne s’est ajouté et vous payez ce que vous voyez.

## Combien en écrire

- **Un seul mot suffit pour commencer** : celui sur lequel vos agents se trompent aujourd’hui. [Votre premier mot](../tutorials/your-first-word.md) demande dix minutes.
- **Peu de projets ont besoin de plus de neuf notices**, soit une heure peut-être de votre temps.
- **Un agent peut rédiger le premier jet** et il est même bon qu’il s’en charge. Mais vous seul pouvez y reconnaître, ou non, votre propre idée ([Pourquoi vous seul acceptez un sens](why-only-you-accept.md)).

## Ce que l’outil ne fait pas

- **Il ne protège que ce qu’il nomme.** Une idée sans notice est aussi exposée qu’avant.
- **Un agent peut lire un mot et ne pas s’y tenir.** Les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> et les remarques<sup>[📚](../lexicon.md#remarque "remark")</sup> sur les noms y pourvoient. Nulle liste de mots, du reste, n’arrête `BasketV2`, qui emploie le bon : [cherchez les idées qui ont dérivé](../how-to/look-for-ideas-that-drifted.md) de temps à autre.
- **C’est au début d’un projet qu’il sert le mieux** ou lorsque paraît une seconde variété d’une même chose.
- **Il ne compare pas une notice à ce que fait le code.** Ce soin revient à vos tests, ainsi qu’à une personne ou à un agent qui lise les deux.

[Ce qu’il apporte](what-it-brings.md) en donne les mesures.

<!-- translates eb3a83203fb0ca23d456ad3453854ae38a48d461 -->
