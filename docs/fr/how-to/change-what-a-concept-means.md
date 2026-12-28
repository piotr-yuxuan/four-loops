# Changer le sens d’un concept

Au terme de ce guide, une [notice](../reference/entry.md) que vous aviez acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup> dira autre chose, avec votre assentiment, et le tout sera conservé dans git. Suivez ce guide quand une idée du projet a changé. Pour une idée qui n’a pas encore de notice<sup>[📚](../lexicon.md#notice "entry")</sup>, [ajoutez un concept](add-a-concept.md) ; si un agent vous demande lequel de deux sens vous voulez, [répondez à sa question](answer-a-question.md).

Un agent propose le nouveau texte et vous l’acceptez ou le déclinez<sup>[📚](../lexicon.md#décliner "decline")</sup> dans un terminal :

```mermaid
sequenceDiagram
  actor You as Vous
  participant Agent
  participant T as Votre terminal
  You->>Agent: ce que vous voulez désormais, avec vos mots
  Agent->>You: une proposition attend à côté de la notice
  Note over You,Agent: tant que vous n’acceptez pas, la notice compte telle qu’elle était
  You->>T: four-loops accept
  T->>You: les lignes qui changeraient
  alt vous tapez yes
    T->>You: la proposition devient la notice et une ligne la valide dans git
  else vous tapez no
    T->>You: la proposition est retirée et la notice demeure
  end
```

Vous pouvez aussi [modifier la notice vous-même](#modifier-vous-même-la-notice), sans agent.

L’exemple est le concept<sup>[📚](../lexicon.md#concept "concept")</sup> *Basket*, le panier, d’un petit programme, `groceries` : il contient ce que vous allez acheter. Mercredi, le magasin n’avait plus de coriandre et votre panier, à la commande suivante, vient de la perdre sans un mot.

## Faire proposer le changement

Dites à l’agent, avec vos mots, ce que vous voulez désormais :

> Un article que le magasin n’a plus, je le veux encore. Laissez-le dans le panier, afin que la prochaine commande le prenne.

Il écrit le nouveau texte tout entier à côté de la notice, dans `src/groceries/basket/CONCEPT.proposed.md`. Si le concept a des [assertions](../reference/claims.md) et que le changement les touche, il écrit aussi `CONCEPT.proposed.als`. La notice elle-même, il n’a pas le droit de la modifier : Claude Code le lui refuse, par les réglages et par [le guichet (*hook*)](../reference/hook.md) que `four-loops init` a donnés au projet. Il lance ensuite le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> :

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

Le contrôle réussit : une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> ne compte encore pour rien et tous les autres agents s’en tiennent à la notice telle qu’elle était.

## Lire ce qui changerait

Lancez, dans votre propre terminal, la commande que donne la dernière ligne. Elle montre les lignes qui changent, chacune sous sa section :

```console
$ cd '/home/me/groceries' && four-loops accept

Basket, in src/groceries/basket/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Operational principle
- pay for. An item that the shop has run out of is taken out, and named.
+ pay for. An item that the shop has run out of is not paid for. It stays in the basket, marked so, and the next order
+ takes it.

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
>
```

Est-ce là ce que vous vouliez dire, et est-ce là tout ce qui change ? Voilà les deux questions à vous poser. Si le concept a des assertions<sup>[📚](../lexicon.md#assertion "claim")</sup>, la commande dit aussi si elles tiennent.

## L’accepter ou la décliner

**Pour accepter**, tapez `yes`, avec votre raison si vous voulez en donner une. Vos mots sont conservés avec l’acceptation :

```console
> yes, I do want the coriander
Accepted: Basket.
```

La proposition prend la place de la notice et la page des mots, dans `AGENTS.md`, est récrite si la ligne du concept a changé.

**Pour décliner**, tapez `no`. Dites pourquoi et dites-le aussi à l’agent : votre raison n’est conservée que dans [le journal](find-out-whether-it-helps.md), qu’il ne lit pas.

```console
> no, say it without speaking of the shop
Declined: the proposal of Basket is removed, and it stands as you last accepted it. Your reason: say it without speaking of the shop
```

Sans vous la faire relire, `four-loops decline basket` fait de même.

**Si vous ne savez pas encore**, appuyez sur Entrée. Rien ne change et la proposition attend.

## La valider dans git

Copiez la dernière ligne qu’affiche la commande et lancez-la. Tant que votre acceptation n’est pas validée, aucun autre arbre de travail ne la reçoit. La ligne valide ce que la commande a écrit, ainsi que les nouveaux concepts que nomme la page, et rien d’autre de ce que vous avez pu indexer :

```console
This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Basket' -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md'
```

Demandez ensuite à l’agent d’accorder le code au nouveau sens : rien n’y a encore changé.

## Modifier vous-même la notice

Écrivez directement dans `CONCEPT.md`, puisqu’il est à vous. Supposez que vous soyez las de lire `CheckoutManager` dans le code et que vous ajoutiez une ligne aux mots à éviter dans la notice d’*Order*, la commande :

```markdown
- checkout: say order
```

Le contrôle voit que le texte n’est plus celui que vous avez accepté. Il ne peut savoir qui l’a changé ; aussi vous interroge-t-il :

```console
$ four-loops check
awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`four-loops accept order` montre maintenant le texte entier, parce que seule l’empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> du précédent fut conservée ; `git diff` montre ce qui a changé. Tapez `yes` et validez avec la ligne qu’elle affiche. Si la modification n’est pas de vous, appuyez sur Entrée et remettez l’ancien texte avec git.

## Voir aussi

- [Acceptation](../reference/acceptance.md) : tous les cas et ce qui est consigné ;
- [Pourquoi vous seul acceptez un sens](../why/why-only-you-accept.md).

<!-- translates 945ccfc3af33748fcb5ee1fb1c134ad638232bbb -->
