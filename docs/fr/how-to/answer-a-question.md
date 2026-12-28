# Répondre à une question

Au terme de ce guide, votre réponse est conservée et vous savez ce qu’un agent en fait. Ce guide vous sert quand un agent a trouvé deux lectures d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> : il ne choisit pas entre elles, mais vous soumet un petit cas à deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>. Quand c’est un texte qui attend votre oui et non une question<sup>[📚](../lexicon.md#question "question")</sup>, voyez [Changer le sens d’un concept](change-what-a-concept-means.md).

L’exemple vient d’un petit programme, `groceries`, qui fait vos commissions. Dans chaque panier, un article peut être choisi comme cadeau, que le magasin emballe. Un agent a découvert que la notice de *Basket*, le panier, ne dit pas ce que devient le cadeau quand son article est retiré.

## Voir ce qui attend

Lancez le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>. Il nomme chaque question ouverte et n’en réussit pas moins :

```console
$ four-loops check
awaiting the owner: question: gift-taken-out, about Basket, is open
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops question answer gift-taken-out`
```

Répondez avant de lire le commit qui contient la question : son fichier montre en clair laquelle des issues a la préférence de l’agent.

Choisissez ensuite où répondre :

| Où | Quand | Ce que vous faites |
|---|---|---|
| [Dans la boîte de dialogue de Claude](#répondre-dans-la-boîte-de-dialogue-de-claude) | vous employez Claude Code | choisir une ligne |
| [Dans un terminal](#répondre-dans-un-terminal) | vous ne voulez d’aucun agent pour cela | taper un numéro |
| [Dans la conversation](#répondre-dans-la-conversation) | vous parlez déjà avec un agent | le dire dans vos propres mots |

## Répondre dans la boîte de dialogue de Claude

Lancez Claude Code à la racine du projet et tapez :

```text
/open-questions
```

Ou bien demandez à Claude quelles questions vous attendent. Il ouvre une boîte de dialogue pour chaque question, l’une après l’autre. Les mots sont ceux du fichier de la question, quoi que Claude en fasse :

```text
Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the chocolates out of the basket. She goes to the checkout. You choose what becomes of a gift whose item has been taken out.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Nothing is wrapped, until she chooses another gift.
    She pays for nothing that she took out, but she has one more thing to do.
  The chocolates are still the gift, and she pays to have them wrapped.
    She has nothing to do, but she pays to wrap what she will not get.
```

**Choisissez l’issue que vous avez en tête.** Si vous étiez Ada, que voudriez-vous voir à l’écran ? `Not now` (pas maintenant) vient en premier parce que l’application de bureau ouvre la boîte de dialogue avec la première ligne sélectionnée : rien n’est conservé tant que vous n’avez pas choisi une issue ou tapé `neither` (ni l’une ni l’autre). Cela fait, un avis le dit et c’est alors seulement qu’il vous apprend ce que l’agent aurait choisi :

```text
four-loops: Your answer is kept: Nothing is wrapped, until she chooses another gift.
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
```

L’application peut replier cet avis en une seule ligne ; aussi Claude le répète-t-il dans son dernier message, pour tout ce à quoi vous avez répondu. Si la raison vous fait changer d’avis, dites-le à Claude, qui rouvre la boîte de dialogue.

Quand vous préférez ne choisir aucune des deux :

- **Aucune des issues n’est la bonne** : tapez `neither`, suivi de ce qui devrait arriver, `neither, ask her when she takes it out` (ni l’une ni l’autre, lui demander quand elle le retire). La réponse est conservée avec vos mots ;
- **Vous voulez ajouter des mots à une issue ou demander quelque chose** : tapez-les, `the first, she took them out` (la première, elle les a retirés). La boîte de dialogue n’en conserve rien : Claude le lit et, si cela tranche la question, l’enregistre pour vous, comme [dans la conversation](#répondre-dans-la-conversation). Si vous y aviez déjà répondu vous-même et non par un agent, il rouvre plutôt la boîte de dialogue, pour que vous choisissiez ;
- **Vous ne comprenez pas le cas** : dites-le. Claude demande de nouveau, avec un cas plus petit ;
- **Le cas n’importe pas aujourd’hui** : choisissez `Not now`. La question reste ouverte et ne bloque rien ;
- **Vous en avez assez** : fermez la boîte de dialogue. Claude s’arrête là et les autres questions attendent.

<details><summary>La boîte de dialogue dit <code>four-loops did not put this question</code> (four-loops n’a pas posé cette question)</summary>

Son guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) ne fonctionne pas dans cette session et rien de ce que vous choisissez n’est conservé. Lancez Claude Code à la racine du projet, [mettez le projet à jour](update-what-init-gave.md) ou répondez dans un terminal.

</details>

## Répondre dans un terminal

Lancez la commande que donne le contrôle, dans un terminal à vous. `four-loops question show` affiche toutes les questions qui vous attendent, chacune avec son nom et sa commande :

```console
$ cd '/home/me/groceries' && four-loops question answer gift-taken-out

About Basket, from claim GiftIsItsOwn, asked on 2026-12-22.

Ada puts ten items in her basket, and chooses the chocolates as the gift to be wrapped. On Friday she takes the
chocolates out of the basket. She goes to the checkout. You choose what becomes of a gift whose item has been
taken out.

1. Nothing is wrapped, until she chooses another gift. She pays for nothing that she took out, but she has one more
thing to do.
   The entry would then say: "A basket whose gift is taken out has no gift, until another is chosen."

2. The chocolates are still the gift, and she pays to have them wrapped. She has nothing to do, but she pays to wrap
what she will not get.
   The entry would then say: "The gift in a basket stays when its item is taken out."

Answer `1`, `2` or `neither`, with words after it if you like, or `not yet`. Anything else changes nothing.
> 1, she took them out

Your answer is kept. The recommendation was 1: Somebody who takes an item out of the basket expects not to pay for it in any way.

Enter keeps your answer; another one replaces it, and `not yet` opens the question again.
>
```

Ici les issues portent des numéros et vos mots suivent le numéro. La phrase placée sous chacune est ce que la notice de *Basket* dirait désormais. Si la raison vous fait changer d’avis, tapez une autre réponse. Sinon, appuyez sur Entrée. `not yet` (pas encore) laisse la question ouverte et Entrée seule, à la première invite, ne change rien.

<details><summary>La dernière ligne du contrôle donne deux commandes</summary>

Une notice attend aussi. Lancez les deux commandes dans leur ordre : une question sur cette notice vient avant `four-loops accept`, puisque votre réponse peut changer le texte que vous accepteriez. Si vous répondez `not yet`, passez tout de même à la seconde.

</details>

## Répondre dans la conversation

Dites à l’agent : « La première. Elle les a retirés. » Il l’enregistre pour vous, avec vos mots, et vous dit quelle issue il vous a entendu choisir, ce qui était recommandé et pourquoi :

```console
$ four-loops question answer gift-taken-out --choice 1 --words "She took them out."
Tell the owner this in your last message:

Your answer is kept: Nothing is wrapped, until she chooses another gift. Your words: "She took them out."
The recommendation was: Nothing is wrapped, until she chooses another gift.
Its reason: Somebody who takes an item out of the basket expects not to pay for it in any way.
To change your answer, say so.
...
```

S’il vous a mal compris ou si la raison vous fait changer d’avis, dites-le, sur-le-champ ou plus tard. Il n’attend pas pour autant : il passe à la question suivante.

<details><summary>Le contrôle dit qu’une question <code>was answered through an agent</code> (a reçu sa réponse par un agent)</summary>

Quand une phrase découle de votre réponse, vous la verrez en acceptant et il n’y a rien de plus à faire. Quand aucune n’en découle, comme après `neither`, rien d’autre ne vous montrerait une réponse donnée en votre nom. Le contrôle vous demande donc de la confirmer :

```console
awaiting the owner: question: gift-taken-out was answered through an agent
```

`/open-questions` pose de nouveau cette question, avec la réponse qui fut enregistrée. Choisissez la même issue ou tapez `neither` ; vos mots sont conservés avec elle. Ou bien lancez `four-loops question answer gift-taken-out` dans un terminal et donnez de nouveau la réponse.

</details>

## Faire suivre la réponse d’effet

Dites à l’agent de poursuivre ou annoncez-lui que vous avez répondu. Une réponse ne change par elle-même aucune notice et la suite dépend de ce que vous avez choisi :

```mermaid
flowchart TD
  Q["Vous répondez à la question"] -->|"une issue"| S{"L’issue donne-t-elle une phrase à la notice ?"}
  Q -->|"aucune des deux"| W["Vos propres mots disent ce qui doit suivre"]
  S -->|"oui"| P["Un agent écrit la phrase dans une proposition de la notice"]
  S -->|"non"| C["Un agent change le code, ou les assertions"]
  P --> A["Vous la lisez à la place qu’elle y prend et vous acceptez"]
```

La commande dit laquelle de ces suites est la vôtre et, après une boîte de dialogue, Claude vous le dit :

```console
What follows: an agent writes this sentence in the proposal of the entry, `CONCEPT.proposed.md`, and the claim that states it in `CONCEPT.proposed.als`, for the owner to accept:

  A basket whose gift is taken out has no gift, until another is chosen.

`four-loops check` keeps a note until an entry holds it.
```

Vous relisez la phrase quand vous [acceptez la proposition](change-what-a-concept-means.md). Votre réponse est validée dans git avec cette acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup>.

## Voir aussi

- [Questions](../reference/questions.md) : le fichier, toutes les sortes de réponse et la manière de retirer une question ;
- [Énoncer une assertion](state-a-claim.md) : d’où vient cette question.

<!-- translates 7a62ff96a0101baaa9e808be103529203e4e9596 -->
