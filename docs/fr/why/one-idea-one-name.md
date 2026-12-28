# Une idée, un nom

**Un agent peut écrire un second type pour une idée que votre programme possède déjà, sans que rien dans le code dise que les deux ne font qu’un.** four-loops vous fait d’abord consigner l’idée, en quelques lignes de Markdown ordinaire. Cette page montre, sur une petite modification, ce qui tourne mal sans cela, pourquoi les remèdes habituels viennent trop tard et ce qui change dès qu’on le fait.

## Une modification

Un petit programme en Python fait vos commissions. Ce que vous êtes sur le point d’acheter a sa place dans le code, un `Basket`, le panier, dont l’écran montre le contenu :

```python
# src/groceries/basket/basket.py: what somebody is about to buy
@dataclass
class Basket:
    items: Counter[str]  # how many of each
```

Quelques semaines plus tard, vous demandez à un agent : *Que je puisse racheter les commissions de la semaine passée.* Il ouvre `src/groceries/order/`, où sont les commandes passées, n’y trouve aucun type qui contienne des choses à acheter et en écrit un, avec ce qu’il faut pour le faire marcher :

```python
# src/groceries/order/again.py
@dataclass
class Cart:
    lines: list[tuple[str, int]]
    total: Decimal


class CartManager:
    def buy_again(self, last: Order) -> Cart: ...
```

Le code est soigné, ses tests passent et voilà un bouton qui fait ce que vous aviez demandé. Vous fusionnez.

## Ce que dit maintenant le programme

Le lundi, vous mettez du lait dans le panier. Le mardi, vous pressez le nouveau bouton et passez à la caisse :

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/two-answers-dark.svg">
  <img alt="Le lundi, vous mettez du lait dans le panier ; le mardi, vous rachetez les commissions de la semaine passée. À la caisse, on demande ce que vous allez payer : Basket répond du lait ; Cart, que le nouveau bouton a rempli, répond des œufs et du pain. Le mois suivant, ils sont davantage : Trolley, BasketV2, CartManager, CartItemDTO, ShoppingBagService." src="../diagrams/two-answers-light.svg">
</picture>

L’écran montre le `Basket`, avec du lait. Le bouton paie le `Cart`, avec des œufs et du pain.

- **Les deux réponses se contredisent là où cela fait mal.** Vous payez ce que vous n’avez pas vu et nul ne peut dire, d’après le code, si les deux sont faits pour différer ou si l’auteur du second ignorait que le premier existât.

- **Rien ne vous a averti** : chaque type fait exactement ce que disent ses tests.

## Comment cela se propage

- **L’agent suivant copie.** Il cherche de quelle manière ce programme contient ce que l’on achète et en trouve deux. Dans une expérience, quand un fichier sur trois s’écartait de ce qu’un modèle aurait écrit de lui-même, 21 % du code nouveau s’en écartait avec lui ; avec deux fichiers sur trois, 49 % ; avec les trois, 96 % ([Zhu et autres](https://arxiv.org/abs/2610.38244), prépublication).

- **Les noms s’accumulent.** Chacun de ceux-ci fut raisonnable en son jour :

  | On demandait | Un agent écrivit |
  |---|---|
  | une page d’offres | `Trolley`, dans `offers/` |
  | un emballage de cadeau | `BasketV2`, à côté de `Basket`, pour ne pas le casser |
  | une application pour le téléphone | `CartItemDTO` et `CartResponse`, dans `api/` |
  | un bon d’achat à la caisse | `CheckoutCart`, avec un `CartTransactionManager` |
  | un panier que deux personnes partagent | `ShoppingBagService`, avec un `BagState` à lui |

- **Un changement peut n’atteindre qu’un des endroits.** Vous demandez que nul ne puisse commander plus de dix exemplaires de quoi que ce soit. Un agent trouve l’un de ces types, le change et vous dit, sans mentir, que c’est fait.

- **Un mot prend plusieurs sens.** Un *article* est à présent une ligne du panier, un produit en rayon et une ligne du ticket. Demandez que l’on trie les articles : un agent peut vous entendre de trois façons.

- **Vous perdez la maîtrise de votre propre programme.** Vous avez fusionné chacun de ces changements, dont chacun était raisonnable. Pourtant, pour dire ce que quelqu’un est sur le point de payer, il vous faut désormais lire le code du programme.

L’exemple est inventé, non le défaut : dans un projet réel de vingt-sept jours, des agents en vinrent à écrire huit types nommés `Outcome`, dans huit modules.

## Pourquoi l’agent l’a fait

- **Ce n’était pas négligence.** Il a lu votre demande, qui parle des commissions de la semaine passée, et le dossier des commandes passées, qui ne dit rien des paniers. Il a écrit ce que l’une et l’autre suggéraient.

- **Il lui manquait une phrase** : *dans ce programme, ce que quelqu’un est sur le point d’acheter est en un seul endroit, que voici.*

- **Il ne pouvait pas davantage s’en souvenir.** Quelqu’un qui aurait travaillé au programme au printemps l’aurait peut-être pu. Un agent commence chaque session sans cette mémoire.

## Pourquoi les remèdes habituels viennent trop tard

| Remède | Ce qu’il voit | Ce qui lui échappe ici |
|---|---|---|
| Les tests | le code fait ce que son auteur voulait dire | `Cart` le fait |
| Un détecteur de copies | les textes et les structures qui se répètent | `Basket` et `Cart` n’ont en commun ni nom, ni champ, ni ligne |
| Une relecture du changement | un nouveau type bien tourné | le type qu’il répète n’est pas dans le changement |
| Un changement de nom | les noms | `BasketAgain` est encore un second type |

Tous quatre regardent le code ; or ce qui manque n’est pas dans le code.

## Ce que l’on écrit d’abord

Chaque idée reçoit une *notice*<sup>[📚](../lexicon.md#notice "entry")</sup> : un seul fichier, `CONCEPT.md`, à côté du code de l’idée ou, quand il ne vous appartient pas d’ordonner ce code, dans un dossier de mots. Voici une partie de celle de *Basket* ([le format entier](../reference/entry.md)), suivie de ce à quoi chaque ligne répond ci-dessus :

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

- **Le but** (*Purpose*) parle à un agent à qui l’on vient de demander une nouvelle façon d’acheter.
- **Le principe de fonctionnement** (*Operational principle*), courte histoire où l’idée fait son office, dit ce que devient le lait.
- **Les mots à éviter** (*Words to avoid*) sont ceux dont les agents allaient se servir.
- **La dernière ligne** dit où se prend la décision.

four-loops nomme **concept**<sup>[📚](../lexicon.md#concept "concept")</sup> une telle idée, d’après [Daniel Jackson](concept-design.md) : un but, que servent quelque chose que le programme garde en mémoire et quelques actions. *Basket* en est un, puisque le programme fait avec lui quelque chose pour vous. Un article n’en est pas un : il fait partie de ce qu’un panier garde.

## La même modification, avec la notice

```mermaid
sequenceDiagram
  actor You as Vous
  participant Agent
  participant Page as La page dans AGENTS.md
  participant Code
  Agent->>Page: la lit au début de la session
  Page-->>Agent: Basket contient ce que l’on est sur le point d’acheter. À éviter : cart
  You->>Agent: Que je puisse racheter les commissions de la semaine passée
  Agent->>Code: met dans le panier les articles de la semaine passée
  Code-->>You: lait, œufs, pain : à l’écran comme sur la note
```

Aucun type ne s’est ajouté et vous payez ce que vous voyez.

## Combien en écrire

- **Un seul mot est un début** : celui sur lequel vos agents se trompent aujourd’hui. [Votre premier mot](../tutorials/your-first-word.md) prend dix minutes.
- **Peu de projets ont besoin de plus de neuf notices**, soit une heure peut-être de votre temps.
- **Un agent peut rédiger le premier jet** et même le devrait. Ce que vous seul pouvez faire, c’est d’y reconnaître, ou non, votre propre idée ([Pourquoi vous seul acceptez un sens](why-only-you-accept.md)).

## Ce que l’outil ne fait pas

- **Il ne protège que ce qu’il nomme.** Une idée sans notice est aussi exposée qu’avant.
- **Un agent peut lire un mot et ne pas s’y tenir.** Les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> et les remarques<sup>[📚](../lexicon.md#remarque "remark")</sup> sur les noms sont là pour cela. Nulle liste de mots, du reste, n’attrape `BasketV2`, qui dit le bon : [cherchez les idées qui ont dérivé](../how-to/look-for-ideas-that-drifted.md) de temps à autre.
- **Il est le plus utile au début d’un projet** ou lorsque survient une seconde sorte de quelque chose.
- **Il ne compare pas une notice à ce que fait le code.** Cela revient à vos tests, ainsi qu’à une personne ou à un agent qui lise l’une et l’autre chose.

[Ce qu’il apporte](what-it-brings.md) donne ce que l’on a mesuré de tout cela.

<!-- translates eb3a83203fb0ca23d456ad3453854ae38a48d461 -->
