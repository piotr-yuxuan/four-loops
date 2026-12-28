# La notice d’un concept

Une notice<sup>[📚](../lexicon.md#notice "entry")</sup> dit à quoi sert une idée d’un projet, dans les mots du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>. C’est le fichier `CONCEPT.md` du dossier du concept<sup>[📚](../lexicon.md#concept "concept")</sup>, lequel se trouve n’importe où sous le dossier que [les réglages](settings.md) nomment dans `concepts`. C’est du Markdown ordinaire sous des titres fixes, afin qu’une personne l’écrive à la main et qu’un programme le lise. Elle n’a pas d’en-tête de métadonnées (*front matter*).

Chacun peut [proposer](acceptance.md) une notice ou un changement dans l’une d’elles ; seul le propriétaire l’accepte<sup>[📚](../lexicon.md#accepter "accept")</sup>. Ce que four-loops en tire pour les agents est dessiné dans [La page des mots](page.md) ; [Une idée, un nom](../why/one-idea-one-name.md) dit à quoi elle sert.

Voici une notice entière :

```markdown
# Order

## Purpose

Settle once what somebody buys and what they paid for it, so that nobody pays twice.

## Operational principle

After an order is placed and paid for, whoever asks later is told what was paid for it, and when.
An order is paid once.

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

## Le nom et les sections

Le titre, première ligne qui contienne quelque chose, est le nom du concept. Deux concepts d’un même projet ne portent jamais le même nom, quelle qu’en soit la casse.

| Section | Contient | |
|---|---|---|
| Purpose | à quoi sert le concept | obligatoire |
| Operational principle | l’histoire qui le montre à l’œuvre | obligatoire |
| State | ce qu’il garde en mémoire | obligatoire |
| Actions | ce qui peut lui arriver | obligatoire |
| Words to use | un mot ou une locution par puce, avec ce qu’il veut dire ici là où cela est utile | peut être omise |
| Words to avoid | un mot ou une locution par puce, avec ce qu’il faut dire à la place | peut être omise |
| What it is not | ce pour quoi un lecteur pourrait le prendre | obligatoire |
| Done here and nowhere else | ce que ne fait aucun autre concept | obligatoire |
| Generic over | sur quels éléments agit le concept, s’il en est | peut être omise |

Les sections viennent dans n’importe quel ordre. Chacune y est une seule fois et contient quelque chose. Leurs titres s’écrivent comme ci-dessus, après `##`, majuscules comprises. Aucun autre titre n’est lu, de quelque niveau qu’il soit : une section n’a pas de section à elle. Une ligne qui contient le nom d’une section et rien d’autre n’est pas du texte de la section qui la précède, mais un titre mal écrit, tel que `**State**` ou `##State`. Dans une puce, comme `* state`, et dans un bloc délimité, c’est du texte.

## Les mots

Une puce commence par `- ` ou `* ` au début de sa ligne et se poursuit sur les lignes en retrait qui la suivent. Les marques d’emphase et de code qu’elle contient sont ôtées. Une puce n’a pas de puce à elle.

Chaque puce donne un seul mot ou une seule locution, jusqu’à son premier deux-points : des lettres, des chiffres et des espaces et, à l’intérieur d’un mot, un trait d’union, une apostrophe, un point ou un tiret bas. Le mot ou la locution peut se trouver entre guillemets doubles. Tout autre signe est refusé, puisqu’on ne trouverait jamais de nom qui le contînt ; le constat nomme le premier. Un mot tel que *I/O* s’écrit comme un nom l’écrirait, `- io` ; deux mots, tels que *result, status*, font deux puces :

```console
error: entry: src/order/CONCEPT.md:29: "result, status" holds "," where no name can: write it as a name would, or give each word its own bullet, with what to say of it after a colon
```

Un **mot à employer** a l’une de ces formes :

| Puce | Sens |
|---|---|
| `- order` | employer *order* |
| `- payment: what was paid for an order, which is final` | employer *payment*, qui veut dire ceci ici : tout ce qui suit le premier deux-points |

Un **mot à éviter** a l’une de ces formes :

| Puce | Sens |
|---|---|
| `- purchase: say order` | dire *order* à la place |
| `- status: say payment, once the order is paid` | dire *payment* à la place, avec une précision : ce qui suit la première virgule |
| `- rule: a claim is to be broken, not obeyed` | rien ne le remplace et voici pourquoi il est évité |
| `- layer` | rien ne le remplace et il n’y a rien à ajouter |

## Les phrases

Une phrase figure dans une notice quand ses mots y figurent, l’un après l’autre et entiers, avec la même casse. Les sauts de ligne et les marques d’emphase et de code ne comptent pour rien. Ainsi `An order is paid once` (une commande ne se paie qu’une fois) figure dans la notice ci-dessus, de même que `After an order is placed` (après qu’une commande est passée), tandis que `paid once on` n’y figure pas.

## Ce qui ne va pas dans une notice

[`four-loops check`](commands.md#check) lit chaque notice et donne d’un seul coup tout ce qui ne va pas dans l’une d’elles, chaque problème avec sa ligne :

| Problème | Sa ligne |
|---|---|
| Le texte n’a pas de titre, ou son titre est vide | la première |
| Du texte précède la première section | celle de ce texte |
| Un titre n’est aucun de ceux ci-dessus | celle du titre |
| Une section y est deux fois | celle de la seconde |
| Une section ne contient rien | celle de son titre |
| Une section obligatoire manque | celle du titre de la notice |
| Une ligne contient le nom d’une section et n’est pas un titre | celle-là |
| Une ligne d’une section de mots n’est dans aucune puce, ou commence une puce à l’intérieur d’une autre | celle-là |
| Une puce est illisible : aucun mot, un signe que ne contient aucun nom, ou rien après le deux-points ou la virgule | celle de la puce |

```console
$ four-loops check
error: entry: src/order/CONCEPT.md:1: no section "What it is not"
error: entry: src/order/CONCEPT.md:29: "transaction:" says nothing after its colon or its comma: write "transaction: say <replacement>", "transaction: <why>" or "transaction" alone
claims: none
walls: 4 files and 6 imports read, 1 file in no concept's folder: src/main.rs
failed: 2 errors
```

## Un concept proposé pour la première fois

Un dossier qui contient un `CONCEPT.proposed.md` et pas de `CONCEPT.md` est, lui aussi, celui d’un concept. Sa notice est contrôlée telle qu’elle est proposée, de même que ses assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, `CONCEPT.proposed.als`. Elle devient la notice une fois que le propriétaire l’a [acceptée](acceptance.md).

<!-- translates 07f067d8adc8bc935c9d9136e986ac0771f1b63c -->
