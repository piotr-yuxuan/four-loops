# Réparer une importation qui franchit une cloison

Au terme de ce guide, `four-loops check` ne trouve aucune importation du dossier d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> vers celui d’un autre et chaque chose importée se trouve où elle a sa place. Ce guide vous sert quand le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> échoue avec une ligne `error: wall:`. Quand une note compte les importations qui *franchiront* une cloison<sup>[📚](../lexicon.md#cloison "wall")</sup>, commencez par [Ranger du code existant sous ses concepts](bring-existing-code-under-its-concepts.md), qui dit quand les réparer.

L’exemple est un petit programme qui fait les commissions, `groceries`. Il a trois concepts : *Basket*, le panier, ce que quelqu’un est sur le point d’acheter ; *Order*, la commande, ce qu’il a acheté et ce qui l’a payé ; et *Pantry*, le garde-manger, ce qu’il y a déjà à la maison. Chaque réparation est montrée en Python et, repliée au-dessous, en Rust. En Clojure, les déplacements sont les mêmes, sur ce que nomment `:require` et `:import`.

## Voir ce qui franchit une cloison

Lancez le contrôle. Il nomme chaque importation et les deux concepts :

```console
$ four-loops check
error: wall: src/groceries/basket/checkout.py:3: 2 imports cross the wall between basket and order: `groceries.order.orders`, src/groceries/basket/screen.py:3 `groceries.order.payment.Payment`. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
error: wall: src/groceries/pantry/shelves.py:3: `groceries.basket.item_id.item_id` crosses the wall between pantry and basket.
...
failed: 2 errors
```

De chaque importation, demandez-vous ce qu’elle fait entrer :

```mermaid
flowchart TD
  I{"Fait-elle arriver quelque chose là-bas, quand ceci arrive ici ?"}
  I -->|"oui"| R["Une réaction : une synchronisation fait l’appel"]
  I -->|"non"| N{"Veut-elle dire la même chose partout ?"}
  N -->|"oui"| H["Un nom, un chemin, une identité ou ce qui les calcule : cela passe au dossier partagé"]
  N -->|"non"| M{"La plupart des fonctions de ce concept en ont-elles besoin ?"}
  M -->|"non"| V["Une valeur qui a un sens : elle reste et une synchronisation la transmet"]
  M -->|"oui"| O["Ne déplacez rien : le propriétaire décide de la frontière"]
```

Dans l’exemple, `orders` est [une réaction](#une-réaction), `item_id` [un nom](#un-nom) et `Payment` [une valeur qui a un sens](#une-valeur-qui-a-un-sens). L’importation qui se trouve dans un test a [une section à elle](#un-test).

## Une réaction

Déplacez l’appel dans une synchronisation<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>, un fichier qui peut importer les deux concepts :

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/a-wall-and-its-door-dark.svg">
  <img alt="Les dossiers de Basket et d’Order ne peuvent s’importer l’un l’autre. Une synchronisation, paying_empties_it, se trouve dans un dossier à elle et peut importer les deux." src="../diagrams/a-wall-and-its-door-light.svg">
</picture>

Ici, *Basket* passe une commande et la paie :

```python
# src/groceries/basket/checkout.py
from groceries.order import orders


def check_out(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

Dites-le en une phrase : *quand une commande est payée, le panier est vidé*. Cette phrase n’appartient à aucun des deux concepts. Elle reçoit un fichier à elle parmi les synchronisations, qui porte son nom. Laissez à *Basket* ce qu’il est seul à savoir, ce qu’il montre et comment on le vide, puis déplacez le reste :

```python
# src/groceries/syncs/paying_empties_it.py
from groceries.basket.basket import Basket
from groceries.order import orders


def pay_for(basket: Basket, pence: dict[str, int]) -> None:
    order = orders.place(basket.shows())
    orders.pay(order, sum(pence[item] for item in basket.shows()))
    basket.empty()
```

`checkout.py` a disparu de *Basket*. Ce qui appelait `check_out`, la ligne de commande par exemple, appelle maintenant `pay_for`.

<details><summary>Une réaction en Rust</summary>

L’importation était `use crate::order::Order;`. *Basket* donne ses articles et leur total ; le reste se déplace :

```rust
// src/syncs/paying_for_it.rs
use crate::basket::Basket;
use crate::order::Order;

pub fn pay_for(basket: &Basket, voucher: bool) -> Order {
    let mut order = Order::place(basket.items());
    order.pay(basket.pence(), voucher);
    order
}
```

Ici, la fonction `pay` apprend quelle est la somme et s’il y a un bon d’achat ; *Order* décide de ce qui a payé. Si la vôtre reçoit un `Payment`, choisissez-le dans ce fichier : `Payment::Voucher` s’il y a un bon, `Payment::Card` s’il n’y en a pas. Si c’est la première synchronisation, déclarez-la aussi : `mod syncs;` à la racine de la crate et `pub mod paying_for_it;` dans `src/syncs/mod.rs`.

</details>

## Un nom

Déplacez son fichier dans le dossier partagé et importez-le de là. *Pantry* conserve l’identité de chaque article et *Basket* avait écrit la fonction qui la calcule :

```python
# src/groceries/pantry/shelves.py
from groceries.basket.item_id import item_id
```

Faut-il savoir ce qu’est un panier pour la comprendre ? Non. Le même article a la même identité, de quelque nom que le magasin l’appelle cette semaine. Elle n’est donc pas plus à *Basket* qu’à *Pantry* :

```console
$ git mv src/groceries/basket/item_id.py src/groceries/shared/item_id.py
```

```python
# src/groceries/pantry/shelves.py
from groceries.shared.item_id import item_id
```

Veillez à ce que rien qui ait un sens ne s’y glisse avec elle. S’il vous faut consulter une notice<sup>[📚](../lexicon.md#notice "entry")</sup> pour expliquer une valeur, celle-ci n’a pas sa place dans le dossier partagé.

<details><summary>Un nom en Rust</summary>

`use crate::basket::ItemId;` devient, une fois le type dans `src/shared/item_id.rs` :

```rust
// src/pantry/mod.rs
use crate::shared::item_id::ItemId;
```

Si c’est le premier fichier à y entrer, déclarez les deux modules : `mod shared;` à la racine de la crate et `pub mod item_id;` dans `src/shared/mod.rs`.

</details>

## Une valeur qui a un sens

Laissez la valeur où elle est. Faites que ce concept demande un simple texte, un nombre ou une liste et qu’une synchronisation le lui transmette. *Basket* montre une ligne sur la dernière commande, avec ce qui l’a payée :

```python
# src/groceries/basket/screen.py
from groceries.order.payment import Payment


def line(items: str, payment: Payment) -> str:
    return f"{items}: {payment.pence}p, by {payment.means}"
```

`Payment` veut dire quelque chose : une commande se paie par carte ou par bon d’achat et *Order* seul en décide. Dans le dossier partagé, il n’appartiendrait à personne. Copié dans *Basket* sous le nom de `CartTransaction`, il serait une seconde réponse à la même question. *Basket* n’en emploie que le texte ; c’est donc ce qu’il demande :

```python
# src/groceries/basket/screen.py
def line(items: str, paid: str) -> str:
    return f"{items}: {paid}"
```

```python
# src/groceries/syncs/last_order.py: the last order is shown with what paid for it.
from groceries.basket import screen
from groceries.order import orders


def last_order() -> str:
    order = orders.last()
    if order is None:
        return "Nothing has been bought yet."
    paid = f"{order.payment.pence}p, by {order.payment.means}" if order.payment else "not paid"
    return screen.line(", ".join(order.items), paid)
```

- **Si une ou deux fonctions ont besoin d’une si grande part de la valeur qu’aucun simple texte ni nombre n’y suffise**, elles sont sans doute dans le mauvais dossier. Déplacez-les tout entières dans les synchronisations ;
- **Si la plus grande part du concept devait se déplacer ainsi**, aucun déplacement de code n’y remédie : voyez [le dernier cas](#un-type-que-reçoit-la-plus-grande-part-dun-concept).

<details><summary>Une valeur qui a un sens, en Rust</summary>

`use crate::order::Payment;` s’en va de la même manière. `line` reçoit `paid: &str` et *Order*, qui connaît ses paiements, dit comment chacun s’écrit, par un `impl Display for Payment` :

```rust
// src/syncs/receipt.rs
use crate::basket::Basket;
use crate::order::Order;

pub fn receipt(basket: &Basket, order: &Order) -> String {
    let paid = order.payment.as_ref().map_or("not paid".to_string(), |payment| payment.to_string());
    basket.line(&paid)
}
```

</details>

## Un test

Le code des tests compte comme tout autre. Demandez ce dont le test a besoin dans l’autre concept :

- **Une fonction auxiliaire qui ne connaît aucun concept**, comme celle qui écrit un dossier provisoire : déplacez-la dans le dossier partagé, en Rust sous `#[cfg(test)]` ;
- **Une valeur de l’autre concept, pour mettre celui-ci à l’essai** : depuis la réparation ci-dessus, ce concept reçoit un simple texte, un nombre ou une liste. Écrivez cette valeur dans le test ;
- **Les deux concepts à l’œuvre** : c’est alors ce qui les relie qu’il éprouve. Déplacez-le dans le `tests/` du projet ou, en Rust, au pied du fichier de cette synchronisation.

## Un type que reçoit la plus grande part d’un concept

Ne déplacez rien et soumettez la frontière<sup>[📚](../lexicon.md#frontière "edge")</sup> au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. *Basket* reçoit le `Payment` d’une commande dans une seule fonction. Supposez que *Report*, le rapport, le reçoive dans neuf fonctions sur dix : transmettre neuf fois un texte ne ferait que cacher que *Report* porte sur les commandes.

Pour le voir, comptez les fonctions qui nomment le type dans ce qu’elles reçoivent ou rendent et donnez ce compte au propriétaire. Le nombre d’importations n’en dit rien, puisqu’un seul `use` peut précéder dix-sept lignes qui en ont besoin.

Il y a trois manières d’en sortir et chacune change le sens d’un concept :

- **Les deux sont un seul concept** et leurs dossiers n’en font plus qu’un ;
- **Le type est ce sur quoi porte le premier concept** et la frontière entre eux se déplace : le type, ou les fonctions, changent de côté ;
- **Le premier concept fait son travail sur n’importe quelle chose d’une certaine sorte** et sa notice le dit sous *Generic over*. Il reçoit alors toute chose de cette sorte et une synchronisation lui donne des commandes.

Ne déplacez jamais dans le dossier partagé un type qui a un sens, à seule fin de vous délivrer des erreurs. Le contrôle réussirait et le concept auquel ce type appartenait serait une notice sans code.

## Contrôler de nouveau

Lancez le contrôle. En Python, lancez auparavant `four-loops page` si un nouveau dossier contient du code, tel `shared/` avec son premier fichier : cela change la configuration des cloisons, ce que le contrôle signale par une note jusqu’à ce qu’elle soit récrite.

```console
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
...
walls: 14 files and 6 imports read, 1 file in no concept's folder: src/groceries/__init__.py
passed; nothing awaits the owner
```

Validez ce fichier avec le code.

## Voir aussi

- [Les cloisons entre les concepts](../reference/walls.md) : quelles importations sont lues et lesquelles ne le sont pas ;
- [Comment les parties œuvrent ensemble](../why/how-the-parts-work-together.md) : pourquoi les réactions ont un dossier à elles.

<!-- translates 62cfb7ea2eadc5427bc0373a6cc83517875e41d2 -->
