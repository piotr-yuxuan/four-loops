# Un projet existant en Rust

Au terme de cette leçon, vous saurez trouver, dans un programme qui existe déjà, une idée qui porte deux noms. Vous saurez en dire le sens en quelques lignes, faire chercher par un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> une lacune dans ce que vous avez dit et déplacer le code là où loge désormais l’idée. Vous l’apprendrez sur un petit programme qui marche, mais qui a commencé à se contredire.

Pour chaque idée d’un programme, four-loops conserve un court texte que les agents lisent avant d’écrire. Il offre [trois voies](../../../README.fr.md#choisir-votre-voie), dont chacune contient la précédente :

- **Les mots** : les textes seuls. [Votre premier mot](your-first-word.md) enseigne cette voie ; c’est la leçon la plus courte.
- **Les mots et les cloisons**<sup>[📚](../lexicon.md#cloison "wall")</sup> : chaque idée a aussi son dossier et le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> trouve toute importation qui mène de l’un à l’autre. [Un nouveau projet en Python](a-new-project-in-python.md) l’enseigne.
- **Les mots, les cloisons et les assertions**<sup>[📚](../lexicon.md#assertion "claim")</sup> : un solveur s’efforce en outre de mettre en défaut quelques phrases des textes. **C’est la voie qu’enseigne cette leçon.**

Comptez quarante minutes environ. Il vous faut Rust, git et `four-loops`, accompagné de Java et d’Alloy ([Installer four-loops](../how-to/install-four-loops.md)). Quelques notions de Rust vous seront nécessaires, mais aucune d’Alloy.

Voici le chemin :

```mermaid
flowchart LR
  see["Voir un programme<br/>se contredire"] --> say["Dire ce que sont<br/>ses deux idées"]
  say --> solve["Faire trouver<br/>par un solveur<br/>un cas oublié"]
  solve --> decide["Le trancher<br/>et accepter<br/>les textes"]
  decide --> move["Déplacer le code<br/>sous les textes"]
```

Tapez chaque commande qui suit un `$`. Ce qu’elle affiche figure au-dessous, où `...` tient lieu de ce que l’on omet ou qui diffère sur votre machine. Quand la page donne un fichier, enregistrez-le en entier, sous le chemin inscrit au-dessus. Sept questions jalonnent le chemin : répondez à chacune par vous-même avant d’en déplier la réponse, car l’étape suivante en dépend.

## Le programme

Il se nomme `groceries` et paie vos commissions. Commencez dans un dossier vide de ce nom :

```console
$ mkdir groceries
$ cd groceries
```

Toute crate a besoin d’un manifeste :

`Cargo.toml` :

```toml
[package]
name = "groceries"
version = "0.1.0"
edition = "2024"
```

Le code tient en trois fichiers. Le premier dit ce qu’est une commande et avec quoi on l’a payée :

`src/order.rs` :

```rust
//! What somebody bought, and what paid for it.

#[derive(Debug, PartialEq)]
pub enum Payment {
    Card(u32),
    Voucher(u32),
}

pub struct Order {
    pub items: Vec<String>,
    pub payment: Option<Payment>,
}

impl Order {
    pub fn place(items: Vec<String>) -> Order {
        let payment = None;
        Order { items, payment }
    }

    pub fn pay(&mut self, payment: Payment) {
        self.payment = Some(payment);
    }
}

#[test]
fn an_order_says_what_paid_for_it() {
    let mut order = Order::place(vec!["milk".to_string()]);
    assert_eq!(order.payment, None);
    order.pay(Payment::Card(120));
    assert_eq!(order.payment, Some(Payment::Card(120)));
}
```

Le deuxième fait le total des commissions et les mène à la caisse. Un bon d’achat règle le tout :

`src/basket.rs` :

```rust
//! What somebody is about to buy, and the way to the checkout.

use crate::order::{Order, Payment};

/// One thing in the cart.
pub struct CartItemDto {
    pub name: String,
    pub pence: u32,
}

/// What came of the checkout.
pub struct TrolleyTotals {
    pub paid_by_voucher: bool,
    pub left_to_pay: u32,
}

/// Pays for what is named. A voucher pays for all of it.
pub fn check_out(names: &[String], voucher: bool) -> (Order, TrolleyTotals) {
    let mut cart = Vec::new();
    for name in names {
        let pence = price(name);
        cart.push(CartItemDto { name: name.clone(), pence });
    }
    let total = cart.iter().map(|item| item.pence).sum();
    let mut order = Order::place(cart.into_iter().map(|item| item.name).collect());
    let mut left_to_pay = total;
    if voucher {
        order.pay(Payment::Voucher(total));
        left_to_pay = 0;
    }
    order.pay(Payment::Card(total));
    (order, TrolleyTotals { paid_by_voucher: voucher, left_to_pay })
}

fn price(name: &str) -> u32 {
    match name {
        "bread" => 140,
        "eggs" => 220,
        "milk" => 120,
        _ => panic!("the shop has no {name}"),
    }
}

/// The line that says what was in the basket, and what paid for it.
pub fn line(order: &Order) -> String {
    let paid = match &order.payment {
        Some(Payment::Card(pence)) => format!("{pence}p, by card"),
        Some(Payment::Voucher(pence)) => format!("{pence}p, by voucher"),
        None => "not paid".to_string(),
    };
    format!("Your {}: {paid}", order.items.join(" and "))
}
```

Le troisième est la ligne de commande :

`src/main.rs` :

```rust
mod basket;
mod order;

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let voucher = names.iter().any(|name| name == "voucher");
    names.retain(|name| name != "voucher");
    let (order, totals) = basket::check_out(&names, voucher);
    println!("{}", basket::line(&order));
    if totals.paid_by_voucher {
        println!("Trolley: paid by voucher, {}p left to pay", totals.left_to_pay);
    }
}
```

Ce que produit le programme reste hors de git :

`.gitignore` :

```text
/target/
```

Faites maintenant quelques commissions, avec le bon d’achat que l’on vous a donné :

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
```

Relisez les deux lignes. Le bon n’a rien laissé à payer et votre carte n’en a pas moins été débitée.

**Question 1.** Le programme se compile et son test réussit. La première ligne vient du type `Payment`, la seconde du type `TrolleyTotals`. Lequel des deux types a tort ?

<details><summary>Réponse</summary>

Aucun, pris isolément : chacun d’eux peut dire avec quoi l’on a payé vos commissions. La faute est qu’il y en ait deux. Une ligne différente remplit chacun d’eux et rien ne lie ces deux lignes, si bien que l’un en est venu à dire *card*, la carte, et l’autre *voucher*, le bon. Si vous réparez la ligne fautive, les deux pourront diverger de nouveau au prochain changement.

</details>

Confiez à git le programme tel qu’il est, puisque c’est de là que vous partez :

```console
$ git init --quiet
$ git add .
$ git commit --quiet -m "Pay for the shopping"
```

## Le préparer pour four-loops

```console
$ four-loops init rust
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
created: AGENTS.md
created: CLAUDE.md
...
created: four-loops.toml
...
```

`init` a vu que la crate contenait du code ; il n’a donc fait qu’ajouter des fichiers à côté : vos trois sources, votre `Cargo.toml` et votre `.gitignore` sont tels que vous les avez laissés. Quatre des nouveaux fichiers vous intéressent aujourd’hui :

- `four-loops.toml` dit que vos concepts<sup>[📚](../lexicon.md#concept "concept")</sup> logeront sous `src/` ;
- `AGENTS.md` contient la page des mots, où chaque agent lit les concepts en commençant. Elle n’en nomme encore aucun ;
- `CLAUDE.md` renvoie Claude Code à cette page ;
- `.claude/settings.json` permet à un agent de lancer le contrôle et lui refuse les actes qui n’appartiennent qu’à vous.

```console
$ git add .
$ git commit --quiet -m "Give the project four-loops"
$ four-loops check
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; nothing awaits the owner
```

La première ligne compte les *claims*, ou assertions, ces phrases qu’un solveur s’est efforcé de mettre en défaut. Vous en écrirez une plus bas. La deuxième parle des *walls*, ou cloisons, qui se dresseront entre les idées du programme et arrêteront toute importation de l’une à l’autre.

**Question 2.** Le programme se contredit toujours. Pourquoi le contrôle réussit-il ?

<details><summary>Réponse</summary>

Il confronte le code à ce que vous avez dit, or vous n’avez encore rien dit. Comme aucune idée n’a de dossier, il n’y a pas de cloison ; comme aucune phrase n’est énoncée, il n’y a rien à mettre en défaut. four-loops ne cherche pas les contradictions dans le code : il revient à qui le lit d’y trouver les idées. C’est l’étape suivante.

</details>

## Trouver les idées

Relisez les trois fichiers et demandez-vous, pour chacun, quel service il vous rend, non ce qu’il conserve.

`basket.rs` contient ce que vous êtes sur le point d’acheter et dit à combien cela se monte. C’est une première idée. Nommez-la *Basket*, le panier, comme le fait le fichier. Son code dit aussi *cart*, dans `CartItemDto`, et *trolley*, dans `TrolleyTotals` : trois noms ; personne n’a dit qu’ils désignaient une seule et même idée.

`order.rs` conserve ce que l’on a acheté et avec quoi on l’a payé. C’est une deuxième idée, *Order*, la commande. Ce qui a servi à la payer est un `Payment`.

Cherchez maintenant ailleurs la même question : *avec quoi a-t-on payé ces commissions ?* `basket.rs` y répond aussi, dans un type à lui, `TrolleyTotals`, avec `paid_by_voucher` (payé par bon) et ce qui reste à payer, `left_to_pay`. `Payment` et `TrolleyTotals` sont donc, eux aussi, **une seule idée sous deux noms** :

```mermaid
flowchart LR
  question["Avec quoi a-t-on<br/>payé les commissions ?"]
  question --> payment["<b>Payment</b><br/>dans order.rs"]
  question --> totals["<b>TrolleyTotals</b><br/>dans basket.rs"]
  payment --> card["<i>la carte</i>"]
  totals --> voucher["<i>le bon d’achat</i>"]
```

Dans un projet de quelque ampleur, vous le feriez avec un agent : la compétence `/concept-design`, que vient d’ajouter `init`, lit le code et vous soumet un petit cas à la fois ([Trouver les concepts d’un projet](../how-to/find-a-projects-concepts.md)).

## En dire le sens

Dotez maintenant chaque idée de sa *notice*<sup>[📚](../lexicon.md#notice "entry")</sup>, un fichier `CONCEPT.md` dans un dossier à elle. Vous êtes le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> de ce projet ; c’est donc à vous de l’écrire, avec vos mots. Voici celle d’*Order* :

`src/order/CONCEPT.md` :

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what paid for it: a voucher, or a card. An order is
paid once.

## State

- For each order: its items and, once it is paid, its payment.

## Actions

- place (items): an order for these items waits to be paid.
- pay (order, pence, voucher): the order is paid: by voucher where there is one, by card where there is none.

## Words to use

- order
- payment: what paid for an order

## Words to avoid

- total: say payment
- transaction: say payment

## What it is not

What somebody is still choosing.

## Done here and nowhere else

Deciding what paid for an order.
```

Le *principe de fonctionnement* (*Operational principle*) est un bref récit où l’on voit l’idée à l’œuvre. Deux autres lignes touchent à ce que vous venez de découvrir : un *total* doit s’appeler un paiement et nul autre qu’*Order* ne décide avec quoi l’on a payé une commande.

La notice de *Basket* dit la même chose de son côté, sous *What it is not* (ce qu’il n’est pas), et congédie les deux autres noms :

`src/basket/CONCEPT.md` :

```markdown
# Basket

## Purpose

Hold what somebody is about to buy, so that they pay for what they see and for nothing else.

## Operational principle

After somebody puts items in the basket, it shows each of them, and what they come to together.

## State

- The items in the basket, each with its price.

## Actions

- put (item): the basket holds this item too, at its price.

## Words to avoid

- cart: say basket
- trolley: say basket

## What it is not

A judgement of how the shopping is paid for: it says what the items come to, and no more.

## Done here and nowhere else

Deciding what somebody is about to pay for.
```

```console
$ four-loops check
awaiting the owner: acceptance: Basket was never accepted
awaiting the owner: acceptance: Order was never accepted
...
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
note: wall: src/order.rs: the code of order is not in its folder yet: 0 of its imports will cross a wall once it is src/order/mod.rs
claims: none
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

Le contrôle lit les deux notices et ne trouve rien à redire à leur forme. Elles sont *en attente du propriétaire* : elles ne comptent pour rien tant que vous ne les avez pas acceptées<sup>[📚](../lexicon.md#accepter "accept")</sup>, et il est encore trop tôt pour le faire. Les deux notes portent sur le code, resté à côté des nouveaux dossiers. Il peut attendre.

## Chercher à mettre une phrase en défaut

La notice dit : *An order is paid once.* Une commande ne se paie qu’une fois. Cela paraît vrai. L’est-ce encore, si chacun fait ce que dit la notice et rien de plus ? On peut poser la question à un solveur, Alloy. Vous énoncez les actions, puis la phrase, et Alloy cherche un cas où l’on suit les actions et où la phrase est fausse. Une phrase ainsi énoncée se nomme une **assertion**.

C’est d’ordinaire un agent qui écrit ce fichier. Aujourd’hui, placez-le vous-même à côté de la notice, puis lisez-le d’un bout à l’autre :

`src/order/CONCEPT.als` :

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Order {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}

-- What is known at one moment: which orders were placed, and the payment of those that are paid.
sig State { placed: set Order, payment: Order -> lone Payment }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o
  post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed
  post.placed = pre.placed
  post.payment = pre.payment ++ o -> p
}
-- Either of them.
pred step[pre, post: State] {
  some o: Order | place[pre, post, o] or (some p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 2
```

- Chaque `sig` désigne une sorte de choses : les commandes, les paiements, qui sont au nombre de deux, et les moments, nommés `State`. À chaque moment, une commande a un paiement au plus, ce que dit `lone`.
- Chaque `pred` est une action de la notice, décrite par ce qui est vrai avant elle et après elle. Pour *payer* une commande, il faut l’avoir passée. Ensuite, les commandes passées restent les mêmes et `++` met ce paiement à la place de celui qu’avait la commande, si elle en avait un.
- L’`assert` est la phrase : quel que soit le pas, une commande qui avait un paiement auparavant a le même ensuite.
- La dernière ligne demande un cas qui mette cette phrase en défaut, parmi tous ceux qui comptent au plus deux choses de chaque sorte.

**Question 3.** Alloy trouvera-t-il un cas ? Regardez la première ligne de `pay`, qui dit quand on peut payer une commande, et sa dernière ligne, qui dit ce qui change alors.

<details><summary>Réponse</summary>

Il en trouvera un. Pour payer une commande, il faut l’avoir passée et rien de plus n’est exigé. Or une commande payée a, elle aussi, été passée : on peut donc la payer une seconde fois et `++` met alors le nouveau paiement à la place de l’ancien.

</details>

```console
$ four-loops check
...
error: claim: src/order/CONCEPT.als:27: PaidOnce breaks: "An order is paid once."
  pre = State$0, post = State$1, o = Order$0
  State$0: placed Order$0; payment Order$0 -> Voucher$0
  State$1: placed Order$0; payment Order$0 -> Card$0
  Order$0, Card$0, Voucher$0
  four-loops question ask <id> --claim order.PaidOnce
claims: 8 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
failed: 1 error; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

La phrase est mise en défaut. Lisez le cas comme un récit. `Order$0` est une commande quelconque, `State$0` et `State$1` sont deux moments qui se suivent :

```mermaid
flowchart LR
  subgraph before["State$0, le moment d’avant"]
    first["Order$0<br/>payée par <b>bon d’achat</b>"]
  end
  subgraph after["State$1, le moment d’après"]
    second["Order$0<br/>payée par <b>carte</b>"]
  end
  first -->|"payer,<br/>une seconde fois"| second
```

Rien dans la notice n’interdit un second paiement : l’action dit que *the order is paid*, la commande est payée, non ce qu’il advient d’une commande qui l’est déjà. (Les huit autres vérifications sont de celles que four-loops [fait de lui-même](../reference/claims.md#les-vérifications).)

**Question 4.** Alloy n’a jamais lu votre code : c’est dans vos mots qu’il a trouvé cette lacune. En quel endroit de `basket.rs` la même mésaventure se produit-elle, trait pour trait ?

<details><summary>Réponse</summary>

Dans `check_out`. Quand il y a un bon d’achat, la fonction s’en sert pour payer la commande, poursuit et, à la fin, paie la même commande par carte. C’est à cause de ce second `pay` que votre carte a été débitée. La faute s’est glissée dans le code par la lacune de la définition.

</details>

## Soumettre le cas au propriétaire

Que doit-il advenir du second paiement ? Ni Alloy ni un agent ne peuvent le dire, car les deux réponses se défendent. La décision touche au sens des mots ; elle revient donc au propriétaire, sous la forme d’une *question* : un seul petit cas, avec deux issues<sup>[📚](../lexicon.md#issue "ending")</sup> entre lesquelles choisir.

D’ordinaire, c’est un agent qui l’écrit. Faites-le à sa place ; vous changerez ensuite de rôle :

`question.toml` :

```toml
case = """
You buy milk and eggs with a voucher that covers them. The checkout takes the voucher for the order. It goes on and,
at the end, charges your card for the same order. You ask what paid for your shopping."""

[[ending]]
happens = "The voucher did. Your card is refused, since the order is paid."
says = "An order is paid once, and what comes after is refused."

[[ending]]
happens = "Your card did. The last payment counts."
says = "An order may be paid again, and its last payment counts."

[recommendation]
ending = 1
because = "Whoever gives a voucher does not expect to pay as well."
```

Posez la question sous un nom de quelques mots, avec la commande que donnait l’erreur :

```console
$ four-loops question ask voucher-then-card --claim order.PaidOnce < question.toml
asked, in .four-loops/questions/voucher-then-card.toml
The owner answers with `cd '.../groceries' && four-loops question answer voucher-then-card`
$ rm question.toml
```

La question est désormais conservée dans le projet ; le fichier que vous avez écrit a donc fait son temps.

Vous voici de nouveau propriétaire. La commande suivante s’arrête et vous attend. Lisez le cas, tapez `1` et vos raisons en quelques mots puis, quand elle vous interroge une dernière fois, pressez Entrée pour garder votre réponse :

```console
$ four-loops question answer voucher-then-card
About Order, from claim PaidOnce, asked on ....

You buy milk and eggs with a voucher that covers them. The checkout takes the voucher for the order. It goes on and,
at the end, charges your card for the same order. You ask what paid for your shopping.

1. The voucher did. Your card is refused, since the order is paid.
   The entry would then say: "An order is paid once, and what comes after is refused."

2. Your card did. The last payment counts.
   The entry would then say: "An order may be paid again, and its last payment counts."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, nobody pays twice

Your answer is kept. The recommendation was 1: Whoever gives a voucher does not expect to pay as well.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
...
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  An order is paid once, and what comes after is refused.

`four-loops check` keeps a note until an entry holds it.
```

La recommandation n’a paru qu’après votre choix, afin qu’il fût bien le vôtre. Vous venez de trancher, en donnant votre raison, un cas que le code avait réglé par accident.

**Question 5.** Si vous lanciez `four-loops check` à cet instant, l’assertion tiendrait-elle ?

<details><summary>Réponse</summary>

Non, elle serait mise en défaut comme auparavant. Votre réponse dit quelle phrase il faut écrire, mais ne change aucun texte. La notice contient toujours l’ancienne phrase et son action *pay* s’applique toujours à une commande déjà payée.

</details>

## Donner suite à la réponse

Entre une assertion mise en défaut et un sens sur lequel chacun se règle, vous prenez deux fois la parole : une fois pour choisir, une fois pour accepter.

```mermaid
flowchart LR
  breaks["Une assertion est<br/>mise en défaut"] -->|"un agent<br/>interroge"| question["Une question :<br/>un seul cas,<br/>deux issues"]
  question -->|"<b>vous<br/>choisissez</b>"| text["Un nouveau texte<br/>pour la notice et<br/>ses assertions"]
  text -->|"<b>vous<br/>acceptez</b>"| meaning["Le sens<br/>que lit<br/>chaque agent"]
```

Vient ensuite le nouveau texte. Un agent le proposerait maintenant à côté de la notice, dans un fichier `CONCEPT.proposed.md`, puisqu’il n’a pas le droit de toucher à la notice même. Ce droit, vous l’avez et vous n’avez pas encore accepté cette notice : changez-la donc directement. Deux phrases diffèrent : la dernière du principe de fonctionnement, qui est désormais celle que vous avez choisie, et l’action *pay*, qui parle de *an order that waits*, une commande qui attend.

`src/order/CONCEPT.md` :

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what paid for it: a voucher, or a card. An order is
paid once, and what comes after is refused.

## State

- For each order: its items and, once it is paid, its payment.

## Actions

- place (items): an order for these items waits to be paid.
- pay (order, pence, voucher): an order that waits is paid: by voucher where there is one, by card where there is none.

## Words to use

- order
- payment: what paid for an order

## Words to avoid

- total: say payment
- transaction: say payment

## What it is not

What somebody is still choosing.

## Done here and nowhere else

Deciding what paid for an order.
```

C’est ensuite le tour des assertions. La première ligne de *pay* s’augmente de `and no pre.payment[o]`, qui dit que cette commande n’a pas encore de paiement, et le commentaire au-dessus du bloc `assert` cite la nouvelle phrase :

`src/order/CONCEPT.als` :

```alloy
-- One sentence of CONCEPT.md, stated so that Alloy can try to break it.

sig Order {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}

-- What is known at one moment: which orders were placed, and the payment of those that are paid.
sig State { placed: set Order, payment: Order -> lone Payment }

-- The two actions, each between the moment before it, `pre`, and the moment after it, `post`.
pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o
  post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed
  post.payment = pre.payment ++ o -> p
}
-- Either of them.
pred step[pre, post: State] {
  some o: Order | place[pre, post, o] or (some p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once, and what comes after is refused."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 2
```

```console
$ four-loops check
...
claims: 9 of 9 checks passed in ...
walls: 3 files and 2 imports read, 3 files in no concept's folder: src/basket.rs, src/main.rs, src/order.rs
passed; 2 await the owner: `cd '.../groceries' && four-loops accept`
```

La définition dit désormais ce qui arrive dans le cas qui manquait. Alloy cherche un moyen de la contourner et n’en trouve aucun parmi les cas qu’il essaie.

**Question 6.** Neuf vérifications sur neuf ont réussi. Le *programme* ne vous débite-t-il plus qu’une fois ?

<details><summary>Réponse</summary>

Non. Vous avez changé deux textes, mais pas une ligne de code : `basket.rs` paie toujours sa commande deux fois. Une assertion qui tient dit que vos phrases s’accordent entre elles, dans de petits cas, et ne dit rien du programme ([Ce que vaut une assertion](../why/what-a-claim-is-worth.md)). Ranger le code sous les mots fera l’objet de la seconde moitié de cette leçon.

</details>

## Accepter les deux notices

Jusqu’ici, tout n’était que brouillon. Faites-en maintenant le sens qui vaut dans ce projet. La commande que voici montre les concepts en entier, l’un après l’autre, et attend votre `yes`. Vous seul pouvez le donner : elle refuse de s’exécuter sans terminal et les réglages qu’a écrits `init` la refusent aux agents ([Pourquoi vous seul acceptez un sens](../why/why-only-you-accept.md)).

```console
$ four-loops accept

Basket, in src/basket/ (1 of 2)

It has no claims.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing. Ctrl-D stops here, and keeps what you accepted.
> yes
Accepted: Basket.

Order, in src/order/ (2 of 2)

As it stands, its claims hold: no case was found against them. They quote 1 of its sentences.
You have not accepted it yet.
This is its whole text.
...
`yes` accepts it, with words after it if you like. Anything else changes nothing.
> yes, an order is paid once
Accepted: Order.

This line keeps it in git, without which no other worktree has it:

git -C '.../groceries' add -- '.four-loops/accepted/basket.toml' ...
```

La dernière ligne valide ce que vous venez d’accepter et laisse de côté tout autre travail que vous auriez en cours. Comme il n’y a ici rien d’autre, les commandes habituelles reviennent au même :

```console
$ git add .
$ git commit --quiet -m "Accept Basket and Order"
```

En acceptant, vous avez aussi fait écrire ce qui se tire des notices. Regardez la page que lit désormais chaque agent :

```console
$ grep '^- \*\*' AGENTS.md
- **Basket** (`src/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket). Done only there: deciding what somebody is about to pay for.
- **Order** (`src/order/`): settle once what somebody buys and what they paid for it, so that nobody pays twice. Avoid: total (say payment), transaction (say payment). Done only there: deciding what paid for an order.
```

Un agent à qui l’on demande d’ajouter une troisième manière de payer apprend désormais, avant de commencer, que la commande, et elle seule, dit avec quoi on l’a payée.

## Déplacer le code d’Order

Les mots sont fixés. C’est maintenant le tour du code, un concept à la fois. Les notes du contrôle vous ont dit par où commencer : aucune des importations d’`order.rs` ne franchira de cloison, alors que deux de celles de `basket.rs` en franchiront une. *Order* passe donc le premier. En Rust, `src/order.rs` et `src/order/mod.rs` sont le même module et il n’y a rien d’autre à changer :

```console
$ git mv src/order.rs src/order/mod.rs
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by card
Trolley: paid by voucher, 0p left to pay
$ four-loops check
note: wall: src/basket.rs: the code of basket is not in its folder yet: 2 of its imports will cross a wall once it is src/basket/mod.rs
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 2 files in no concept's folder: src/basket.rs, src/main.rs
passed; nothing awaits the owner
$ git add .
$ git commit --quiet -m "Move the code of Order into its folder"
```

Le programme marche comme auparavant, contradiction comprise, mais l’une de ses deux idées est à sa place.

## Déplacer le code de Basket

```console
$ git mv src/basket.rs src/basket/mod.rs
$ four-loops check
error: wall: src/basket/mod.rs:3: 2 imports cross the wall between basket and order: `crate::order::Order`, `crate::order::Payment`. A reaction of one to the other belongs in src/syncs/; a name or a value without meaning, in src/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
claims: 9 of 9 checks passed
walls: 3 files and 2 imports read, 1 file in no concept's folder: src/main.rs
failed: 1 error
```

Ce sont les deux importations que la note avait annoncées. Le dossier d’un concept n’a jamais le droit d’importer celui d’un autre : voilà la *cloison*. Elle vient d’arrêter la ligne même par laquelle *Basket* décidait avec quoi l’on payait une commande, alors que la notice d’*Order* réserve cette décision à *Order* seul.

**Question 7.** Le moyen le plus prompt de faire taire cette erreur est de donner à `basket/` un type à lui qui dise avec quoi l’on a payé et de ne rien importer. Que dirait alors le contrôle et qu’auriez-vous obtenu ?

<details><summary>Réponse</summary>

Il passerait, puisque aucune importation ne franchirait de cloison. Et vous retrouveriez `TrolleyTotals` : une seule idée sous deux noms, c’est-à-dire votre point de départ. Voilà pourquoi le message finit par *Do not copy the type*, ne copiez pas le type. Une cloison ne voit que les importations : contre un second type, vous avez les mots que lisent les agents.

</details>

*Basket* garde donc ce qu’il est seul à savoir, quels articles il contient et à combien ils se montent, et ne parle plus de paiements. `TrolleyTotals` a disparu et `CartItemDto` avec lui. Reste un panier, qui en porte le nom :

`src/basket/mod.rs` :

```rust
//! What somebody is about to buy.

/// The items that somebody is about to buy, each with its price in pence.
pub struct Basket(Vec<(String, u32)>);

impl Basket {
    /// A basket with everything that is named.
    pub fn of(names: &[String]) -> Basket {
        Basket(names.iter().map(|name| (name.clone(), price(name))).collect())
    }

    pub fn items(&self) -> Vec<String> {
        self.0.iter().map(|(name, _)| name.clone()).collect()
    }

    /// What the items come to together.
    pub fn pence(&self) -> u32 {
        self.0.iter().map(|(_, pence)| pence).sum()
    }

    /// The line that says what was in the basket, and what paid for it.
    pub fn line(&self, paid: &str) -> String {
        format!("Your {}: {paid}", self.items().join(" and "))
    }
}

fn price(name: &str) -> u32 {
    match name {
        "bread" => 140,
        "eggs" => 220,
        "milk" => 120,
        _ => panic!("the shop has no {name}"),
    }
}
```

*Order* fait ce que dit sa notice. `pay` décide avec quoi l’on paie et refuse une commande déjà payée. *Order* dit aussi comment s’écrivent ses paiements. Le nouveau test n’est autre que votre réponse à la question :

`src/order/mod.rs` :

```rust
//! What somebody bought, and what paid for it.

use std::fmt;

#[derive(Debug, PartialEq)]
pub enum Payment {
    Card(u32),
    Voucher(u32),
}

impl fmt::Display for Payment {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Payment::Card(pence) => write!(f, "{pence}p, by card"),
            Payment::Voucher(pence) => write!(f, "{pence}p, by voucher"),
        }
    }
}

pub struct Order {
    pub items: Vec<String>,
    pub payment: Option<Payment>,
}

impl Order {
    pub fn place(items: Vec<String>) -> Order {
        let payment = None;
        Order { items, payment }
    }

    /// Pays for the order: by voucher where there is one, by card where there is none.
    pub fn pay(&mut self, pence: u32, voucher: bool) {
        assert!(self.payment.is_none(), "an order is paid once: {}", self.items.join(", "));
        self.payment = Some(match voucher {
            true => Payment::Voucher(pence),
            false => Payment::Card(pence),
        });
    }
}

#[test]
fn an_order_says_what_paid_for_it() {
    let mut order = Order::place(vec!["milk".to_string()]);
    assert_eq!(order.payment, None);
    order.pay(120, true);
    assert_eq!(order.payment.unwrap().to_string(), "120p, by voucher");
}

#[test]
#[should_panic(expected = "an order is paid once")]
fn what_comes_after_a_payment_is_refused() {
    let mut order = Order::place(vec!["milk".to_string()]);
    order.pay(120, true);
    order.pay(120, false);
}
```

Les deux s’ignorent désormais. Ce qui les réunit, c’est une phrase qui n’appartient ni à l’un ni à l’autre : *quand on paie son panier, on passe commande de ce qu’il contient*. Une telle réaction d’un concept à un autre s’appelle une *synchronisation*<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>. Elle occupe un fichier à elle dans `src/syncs/`, le seul dossier qui ait le droit d’importer tous les concepts :

`src/syncs/paying_for_it.rs` :

```rust
//! When somebody pays for their basket, an order is placed for what it holds.

use crate::basket::Basket;
use crate::order::Order;

pub fn pay_for(basket: &Basket, voucher: bool) -> Order {
    let mut order = Order::place(basket.items());
    order.pay(basket.pence(), voucher);
    order
}
```

Une deuxième transmet le paiement à la ligne qui s’affiche :

`src/syncs/receipt.rs` :

```rust
//! The receipt shows the basket with what paid for its order.

use crate::basket::Basket;
use crate::order::Order;

pub fn receipt(basket: &Basket, order: &Order) -> String {
    let paid = order
        .payment
        .as_ref()
        .map_or("not paid".to_string(), |payment| payment.to_string());
    basket.line(&paid)
}
```

`src/syncs/mod.rs` :

```rust
//! What happens in one concept because of another, one file for each such reaction.

pub mod paying_for_it;
pub mod receipt;
```

La ligne de commande appelle l’une et l’autre et n’a plus rien à ajouter :

`src/main.rs` :

```rust
mod basket;
mod order;
mod syncs;

use basket::Basket;
use syncs::paying_for_it::pay_for;
use syncs::receipt::receipt;

fn main() {
    let mut names: Vec<String> = std::env::args().skip(1).collect();
    let voucher = names.iter().any(|name| name == "voucher");
    names.retain(|name| name != "voucher");
    let basket = Basket::of(&names);
    let order = pay_for(&basket, voucher);
    println!("{}", receipt(&basket, &order));
}
```

Refaites les mêmes commissions :

```console
$ cargo run --quiet -- milk eggs voucher
Your milk and eggs: 340p, by voucher
$ cargo test --quiet
...
test result: ok. 2 passed; 0 failed; ...
...
$ four-loops check
claims: 9 of 9 checks passed
walls: 6 files and 4 imports read, 1 file in no concept's folder: src/main.rs
passed; nothing awaits the owner
```

Une seule ligne, qui dit vrai. Le fichier resté hors du dossier de tout concept est `main.rs`, qui n’appartient à aucun. Voici où se trouve désormais chaque chose :

```mermaid
flowchart TB
  main["src/main.rs"] --> syncs
  syncs["<b>src/syncs/</b><br/>paying_for_it.rs<br/>receipt.rs"]
  basket["<b>src/basket/</b><br/>ce que l’on est sur<br/>le point d’acheter"]
  wall[["la cloison :<br/>aucune importation,<br/>en aucun sens"]]
  order["<b>src/order/</b><br/>avec quoi<br/>on l’a payé"]
  syncs --> basket
  syncs ~~~ wall
  syncs --> order
```

Chaque flèche figure une importation. La prochaine manière de payer, par carte cadeau peut-être, s’écrira dans `src/order/` ; il n’y a plus de second endroit que l’on puisse oublier.

```console
$ git add .
$ git commit --quiet -m "Let the order alone say what paid for it"
$ git log --format=%s
Let the order alone say what paid for it
Move the code of Order into its folder
Accept Basket and Order
Give the project four-loops
Pay for the shopping
```

## Ce que vous savez faire désormais

- Trouver une seule idée sous deux noms, en vous demandant, pour chaque type, à quelle question il répond ;
- Dire dans une notice le sens d’une idée et en énoncer une phrase de telle sorte qu’un solveur puisse s’efforcer de la mettre en défaut ;
- Lire comme un récit en deux moments le cas qui met une phrase en défaut et décider de ce qui devrait se passer ;
- Dire ce que vaut une assertion qui tient : elle parle de vos mots, non de votre code ;
- Ranger le code sous ses mots, une idée à la fois, dans un programme qui, à chaque étape, marche encore.

## Où aller ensuite

- Dans votre projet, commencez par une séance : [Trouver les concepts d’un projet](../how-to/find-a-projects-concepts.md).
- Puis [rangez-en le code sous ses concepts](../how-to/bring-existing-code-under-its-concepts.md), un à la fois, sur autant de jours qu’il vous plaira.
- Quand une cloison arrête une importation, [réparez-la](../how-to/mend-an-import-that-crosses-a-wall.md).
- Quand une phrase mérite une assertion, [énoncez-la](../how-to/state-a-claim.md).
- Pourquoi tout cela vient avant le code : [Une idée, un nom](../why/one-idea-one-name.md).

<!-- translates fd4c20e9e757542ec78a72a6e3c7b9435d5b0ff2 -->
