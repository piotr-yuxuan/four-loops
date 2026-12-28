# Questions

Une décision qui revient au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> lui parvient sous la forme d’une question<sup>[📚](../lexicon.md#question "question")</sup> : un petit cas à deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>. Il en choisit une et ne voit qu’ensuite ce que recommande celui qui pose la question. Sa réponse est conservée.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-a-question-dark.svg">
  <img alt="question ask ouvre une question. Le propriétaire y répond, ou un agent consigne ce qu’il a dit, que le propriétaire confirme ensuite, à moins qu’il ne réponde autrement. Une réponse est suivie dès qu’une notice acceptée contient sa phrase ; celle qu’un agent a transmise, dès que le propriétaire accepte un texte qui la contient. Le propriétaire peut répondre de nouveau à une question suivie. De chacun de ces trois états, not yet la rouvre." src="../diagrams/states-of-a-question-light.svg">
</picture>

`question withdraw` retire une question en quelque état qu’elle soit ; seul le propriétaire retire celle qui contient une réponse.

| Pour savoir | Lire |
|---|---|
| comment en poser une | [Poser une question](#poser-une-question) et [le cas d’une assertion mise en défaut](#une-assertion-mise-en-défaut) |
| ce que contient son fichier | [Le fichier](#le-fichier) |
| comment le propriétaire la lit et y répond | [show](#show), [answer](#answer) et [dans la boîte de dialogue de Claude](#dans-la-boîte-de-dialogue-de-claude) |
| comment s’en défaire | [withdraw](#withdraw) |
| ce qu’en dit `check` et ce qui reste à faire | [Les suites d’une réponse](#les-suites-dune-réponse) |
| quel est le code de sortie d’une commande | [Codes de sortie](#codes-de-sortie) |

## Poser une question

`four-loops question ask <id>` lit la question sur l’entrée standard, en TOML :

```toml
about = "Order"
from = "checkout.py:41 and receipt.py:17 disagree"
case = """
The network fails at noon while Ada pays, so that her order shows as not paid. At one the bank, which was still at
work, says that it took the money. You choose what the list of orders says from then on."""

[[ending]]
happens = """
Not paid: what the bank says at one is refused. Whoever read it at half past twelve can rely on it, but the money
has to go back, and an order that was paid has to be paid again."""
says = "A payment that failed is never taken up again: what is said after is refused."

[[ending]]
happens = """
Paid: the last word counts. Nothing has to be paid again, but whoever read 'not paid' at half past twelve, and
placed a new order, now gets everything twice."""
says = "A payment that failed may still be said to have gone through."

[recommendation]
ending = 1
because = "Whoever read 'not paid' at half past twelve may already have placed a new order."
```

| Clé | | Contient |
|---|---|---|
| `about` | obligatoire | le sujet, par exemple le nom d’un concept |
| `from` | obligatoire | d’où vient la question |
| `case` | obligatoire | le cas, exposé par ce que l’on voit ou ce que l’on tape |
| `[[ending]]` | deux fois | `happens`, ce qui arrive alors, dont la première phrase est la ligne que le propriétaire choisit [dans la boîte de dialogue de Claude](#dans-la-boîte-de-dialogue-de-claude) ; et `says`, la phrase que contiendrait la notice, qui peut être omise |
| `[recommendation]` | peut être omise | `ending`, 1 ou 2, et `because` ; aucune commande ne la montre avant la réponse, mais elle se trouve en clair dans [le fichier](#le-fichier) |

Toute autre clé est refusée, `asked` et `answer` comprises : il revient à four-loops de les écrire. Un texte qui ne dit rien est refusé aussi : une issue sans phrase n’a pas de `says`.

L’**identifiant** se compose de quelques mots que choisit celui qui pose la question, par exemple `order-paid-once` : une lettre ou un chiffre, puis des lettres, des chiffres, `.`, `_` et `-`, le tout en ASCII. Un identifiant déjà pris est refusé. Une question mal posée et restée sans réponse est [retirée](#withdraw) par celui qui l’a posée, puis posée de nouveau sous le même identifiant : [le journal](journal.md) ne compte alors qu’une question.

La commande affiche le fichier où la question est conservée, puis, en toutes lettres, la commande par laquelle le propriétaire y répond.

### Une assertion mise en défaut

`four-loops question ask <id> --claim order.PaidOnce` pose une question sur [une assertion mise en défaut](claims.md#une-assertion-mise-en-défaut) : le concept<sup>[📚](../lexicon.md#concept "concept")</sup>, nommé [comme le nomme `accept`](acceptance.md#accept), puis le nom de l’assertion<sup>[📚](../lexicon.md#assertion "claim")</sup>. L’entrée standard peut alors être vide, car four-loops remplit lui-même ce qui suit :

| Clé | Valeur |
|---|---|
| `about` | le titre du concept |
| `from` | `claim PaidOnce`, à quoi `check` reconnaît que la question porte sur l’assertion |
| `case` | la mise en défaut de l’assertion, avec sa phrase, puis le contre-exemple, dans les lignes qu’affiche `check`, chacune formant un paragraphe |
| `[[ending]]` | *This cannot happen: the sentence stands, and the claims lack what forbids it.* (Cela ne peut arriver : la phrase demeure et il manque aux assertions ce qui l’interdit.) et *This can happen: the sentence says too much.* (Cela peut arriver : la phrase en dit trop.) |

Ce que l’entrée donne de `case` et des deux issues prend la place de ces textes : un récit se juge plus aisément que des atomes. `about` et `from` y sont refusés. Un `run` mis en défaut parce qu’il ne trouve rien n’a pas de contre-exemple<sup>[📚](../lexicon.md#contre-exemple "counterexample")</sup>, non plus qu’un `check` qui en attendait un ; les deux issues ci-dessus ne disent rien de l’un ni de l’autre, de sorte que l’entrée doit donner le cas et les deux issues.

Une assertion [entre plusieurs concepts](claims.md#les-assertions-entre-concepts) ne fait l’objet d’une question ni d’une façon ni de l’autre : quand le code qui les relie est fautif, aucune des deux issues ne serait vraie. Posez une question sur le concept dont le sens est douteux.

Une assertion qui tient, ou qui n’a pu être vérifiée, ne fait l’objet d’aucune question. Aucune assertion n’est vérifiée dans un fichier qui contient [un mot temporel](claims.md#les-actions-dun-moment-à-lautre) ou [un retour chariot isolé](claims.md#le-fichier), ni dans un fichier dont les faits se contredisent : le refus précise alors lequel de ces cas se présente.

## Le fichier

La question est conservée dans `.four-loops/questions/<id>.toml` : ce qui a été demandé, le jour, sous `asked`, puis, une fois donnée, la réponse :

```toml
[answer]
on = 2026-12-23
choice = "1"
words = "I would have ordered again by then."
relayed = true
followed = 2026-12-24
```

| Clé | Contient |
|---|---|
| `on` | le jour de la réponse |
| `choice` | `"1"`, `"2"` ou `"neither"` (ni l’une ni l’autre) |
| `words` | les mots mêmes du propriétaire, quand il en a donné |
| `relayed` | `true` quand un agent a consigné ce que le propriétaire a dit dans la conversation, absente sinon |
| `followed` | le jour depuis lequel la réponse n’appelle plus aucune suite ([ci-dessous](#les-suites-dune-réponse)) |

La recommandation s’y trouve en clair dès l’origine, de sorte que le diff d’un commit qui contient le fichier la montre. Aussi le propriétaire répond-il aux questions ouvertes avant de lire ce commit.

## show

`four-loops question show <id>` affiche le cas et ses issues, chacune avec sa phrase, si elle en a une : `The entry would then say: "A payment that failed is never taken up again: what is said after is refused."` (La notice<sup>[📚](../lexicon.md#notice "entry")</sup> dirait alors : « Un paiement échoué n’est jamais repris : ce qui est dit ensuite est refusé. »). La commande ne dit rien de la recommandation, pas même qu’il y en a une, tant que la question n’a pas de réponse ; une fois la réponse donnée, elle l’affiche aussi, avec la recommandation. Tant que la question [attend le propriétaire](#les-suites-dune-réponse), l’affichage se termine, en toutes lettres, par la commande qui lui permet d’y répondre. Sans identifiant, la commande affiche ainsi chaque question qui attend le propriétaire : celles qui sont ouvertes, ainsi que celles dont un agent a transmis la réponse et que rien d’autre ne lui montre.

## answer

`four-loops question answer <id>`, que le propriétaire lance dans un terminal, montre le cas et ses issues, puis lit une ligne : le choix, suivi de quelques mots s’il le souhaite, par exemple `1, I would have ordered again by then.` Le choix se termine comme le `yes` d’[`accept`](acceptance.md#accept) : `1?` n’est pas une réponse.

| Ligne | Effet |
|---|---|
| `1`, `2` ou `neither`, suivi ou non de quelques mots | Conserve la réponse, puis montre la recommandation, s’il y en a une. |
| `not yet` (pas encore) | Laisse la question ouverte, ou la rouvre. |
| toute autre chose, une ligne vide comprise | Ne change rien. |

Après la recommandation, la commande lit une seconde ligne. Une ligne vide, la fin de l’entrée, une ligne qui n’est pas une réponse ou le même choix sans aucun mot conservent la réponse et ses mots ; une autre réponse la remplace, ses mots compris ; `not yet` rouvre la question.

Le propriétaire peut répondre de nouveau à une question qui a déjà une réponse, laquelle s’affiche sous les issues ; là aussi, le même choix sans aucun mot conserve les mots. C’est aussi de cette façon qu’il confirme une réponse transmise par un agent : `relayed` disparaît alors. L’écran le dit :

```text
The answer kept until now: 2, on 2026-12-23, as an agent wrote it down: "Two copies."

Answer `1`, `2` or `neither`, with words after it if you like: the same one confirms that answer, another replaces it. `not yet` opens the question again, and anything else changes nothing.
```

**Dans la conversation.** Un agent à qui le propriétaire a donné sa réponse la consigne par `four-loops question answer <id> --choice <choice> --words "<their words>"`, où le choix est `1`, `2`, `neither` ou `not yet`. Cette commande se passe de terminal et marque la réponse comme transmise. Elle affiche ce que l’agent doit dire au propriétaire, dans les termes de [l’avis qui suit une boîte de dialogue](#dans-la-boîte-de-dialogue-de-claude) : la réponse, désignée par le titre de son issue, afin qu’il voie laquelle on a comprise, puis la recommandation, s’il y en a une. Pour `not yet`, elle dit seulement que la question est ouverte. Elle ne remplace jamais une réponse que le propriétaire a donnée lui-même, dans un terminal ou dans la boîte de dialogue de Claude.

Ce qui s’affiche dans le terminal est échappé et ce que l’on a tapé avant une invite est écarté, comme l’explique [`accept`](acceptance.md#accept).

## Dans la boîte de dialogue de Claude

Dans Claude Code, un agent soumet une question au propriétaire par la boîte de dialogue à choix de Claude, celle de l’outil `AskUserQuestion`. Son appel contient une seule question, dont le texte est l’identifiant, par exemple `order-paid-once`, et deux options quelconques. [Le guichet (*hook*)](hook.md#une-question-que-pose-un-agent) y met alors les mots du fichier de la question, sans rien garder de ce que l’agent a écrit :

| Partie | Contient |
|---|---|
| en-tête | `Question` |
| question | le cas, dont chaque paragraphe tient sur une ligne ; pour une question qui a déjà une réponse, celle-ci, désignée par le titre de son issue ; puis `What then? If neither, type: neither, then what is.` (Qu’arrive-t-il alors ? Si ce n’est ni l’une ni l’autre, tapez : neither, puis ce qu’il en est.) |
| première option | `Not now` (pas maintenant), avec le texte `Nothing changes.` (rien ne change) |
| deuxième et troisième options | chacune, dans leur ordre, ce qui arrive dans une issue : la première phrase en est le titre ; le reste, s’il y en a un, le texte placé dessous. Quand les deux commencent par la même phrase, chacune est tout entière un titre |

Rien n’y indique qu’il existe une recommandation, ni sur quoi porte la question, d’où elle vient ou quelle phrase contiendrait la notice : [`show`](#show) affiche tout cela et le propriétaire lit la phrase quand il [accepte](acceptance.md#accept) le texte qui la contient. Ce à quoi un terminal obéirait, ou qu’il ne montrerait pas, est échappé, comme l’explique [`accept`](acceptance.md#accept). Claude Code ajoute une ligne où le propriétaire tape ce qu’il veut. Il n’offre cette boîte ni à un sous-agent ni dans une session où personne n’est là pour répondre ; il refuse celle dont les deux issues annoncent la même chose.

| Réponse dans la boîte | Effet |
|---|---|
| le titre d’une issue | Conserve cette issue comme réponse. |
| `neither`, suivi ou non de quelques mots | Conserve `neither`, avec ces mots. |
| `Not now`, ou aucune réponse | Ne change rien : une réponse déjà conservée demeure. Aucun avis ne suit. |
| toute autre chose, `1`, `2` et `not yet` compris | Ne change rien. L’agent en est averti : si le propriétaire a tranché la question en ses propres termes, on lui dit comment les consigner comme [transmis](#answer), avec le titre de l’issue `1` et celui de l’issue `2`, qui figuraient à la deuxième ligne et à la troisième ; ou, si le propriétaire y avait déjà répondu lui-même, qu’il doit la soumettre de nouveau. |

La réponse est conservée comme dans un terminal : elle vient du propriétaire même et n’a pas été transmise, de sorte qu’elle confirme ou remplace celle qu’un agent avait transmise ; le même choix sans aucun mot conserve les mots ; un fichier qui a changé entre-temps n’est pas écrasé. Quand la question de la boîte de dialogue n’est plus, mot pour mot, ce que donne le fichier, rien n’est conservé et aucun avis ne suit. Une phrase qui a changé entre-temps, que la boîte de dialogue ne montre pas, n’empêche aucune réponse : le propriétaire la lit quand il accepte<sup>[📚](../lexicon.md#accepter "accept")</sup>. L’appel ne contient qu’une question, afin que l’unique réponse rendue soit celle que l’on attend, sous quelque texte que Claude Code la range ; une boîte de dialogue qui montre autre chose, par exemple un aperçu à côté d’une issue, est étrangère à four-loops.

Une fois la réponse conservée, un avis la rappelle au propriétaire et lui apprend, alors seulement, ce qui était recommandé, s’il y avait une recommandation :

```text
four-loops: Your answer is kept: Not paid: what the bank says at one is refused.
The recommendation was: Not paid: what the bank says at one is refused.
Its reason: Whoever read 'not paid' at half past twelve may already have placed a new order.
To change your answer, say so.
```

L’agent reçoit le même avis, qu’il doit rapporter au propriétaire dans son dernier message, puis [ce qui s’ensuit](#les-suites-dune-réponse). Pour changer une réponse, on soumet de nouveau la question dans une boîte de dialogue.

Pour savoir si la réponse est bien celle du propriétaire, on s’en remet à Claude Code, qui rapporte ce que son utilisateur a choisi. Un programme qui répond aux boîtes de dialogue de Claude à la place du propriétaire répond aussi à celle-ci, de même qu’un script peut taper dans un terminal.

## withdraw

`four-loops question withdraw <id>` retire une question devenue sans objet ou qui doit être posée de nouveau. Seul le propriétaire, dans un terminal, retire celle qui contient une réponse ou dont le fichier est illisible.

## Les suites d’une réponse

À elle seule, une réponse ne change aucune notice. `answer` dit, pour finir, ce qui s’ensuit :

- L’issue choisie comporte une phrase : un agent l’écrit dans la [proposition](acceptance.md) de la notice, avec l’assertion qui l’énonce, afin que le propriétaire l’accepte ;
- Elle n’en comporte aucune : c’est le code qui doit changer, non une notice. Quand une assertion mise en défaut a suscité la question, ce sont les assertions, ou la phrase qu’elles énoncent, qu’un agent corrige dans une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> ;
- `neither` : les mots du propriétaire disent ce qui doit s’ensuivre.

Jusque-là, [`four-loops check`](commands.md#check) donne une ligne pour chaque question qui appelle encore une suite et n’en réussit pas moins :

| Ligne | Quand |
|---|---|
| `awaiting the owner: question: order-paid-once, about Order, is open` | aucune réponse n’est donnée |
| `awaiting the owner: question: order-paid-once was answered through an agent` | la réponse a été transmise et rien d’autre ne la montre au propriétaire : elle ne comporte aucune phrase, ou en comporte une qui figurait déjà dans la notice acceptée |
| `note: question: order-paid-once was answered, and no entry holds yet "..."` | la phrase choisie ne figure dans aucune notice, lue telle qu’elle est proposée quand une proposition attend |

Une fois que le propriétaire a accepté un texte qui contient la phrase, la réponse est marquée `followed` (suivie) et `check` n’en dit plus rien, même si le propriétaire accepte plus tard un autre texte qui ne la contient pas. Une réponse que le propriétaire a donnée lui-même est marquée aussitôt quand la notice acceptée contient déjà sa phrase.

Un fichier illisible est une erreur. De même un fichier dont le nom n’est pas un identifiant, telle la copie que laisse un programme de synchronisation de dossiers ; la ligne donne alors la commande par laquelle le propriétaire le retire.

## Codes de sortie

| Code | Quand |
|---|---|
| 0 | C’est fait ; pour `answer` dans un terminal, quoi que tape le propriétaire. |
| 1 | C’est refusé : ce qui est demandé n’est pas une question, son identifiant est pris, l’assertion tient ou n’a pas de verdict, `answer` est lancée sans terminal ni `--choice`, un agent prétend remplacer une réponse du propriétaire, on retire sans terminal une question qui a une réponse, un fichier est illisible ou a changé entre-temps. |
| 2 | Le projet n’a aucune question, aucun concept ou aucune assertion de ce nom, ou il a plusieurs concepts de ce nom, l’identifiant ou le choix est illisible, ou il n’y a pas de projet. |

<!-- translates e28f82e8263a9ce0e6335170dd1e397983acb1cb -->
