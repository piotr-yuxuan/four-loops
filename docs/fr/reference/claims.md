# Les assertions d’un concept

Une assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> énonce en Alloy une phrase d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup>, afin qu’un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> puisse s’efforcer de la mettre en défaut. Les assertions d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> sont le fichier `CONCEPT.als` de son dossier, à côté de sa [notice](entry.md) ; un concept peut n’en avoir aucune. [`four-loops check`](commands.md#check) les vérifie. Une phrase que plusieurs concepts tiennent ensemble s’énonce dans un fichier de plus, `TIES.als`, dont parlent plus longuement [les assertions entre concepts](#les-assertions-entre-concepts).

```mermaid
flowchart LR
  file["CONCEPT.als"] --> reads{"Alloy le lit et<br/>il ne contient aucun<br/>mot du temps"}
  reads -->|oui| consistent{"une instance<br/>satisfait<br/>tous les faits"}
  consistent -->|oui| rest{"chaque autre<br/>vérification trouve<br/>ce qu’elle cherche"}
  rest -->|oui| pass["passed, réussi"]
  rest -->|"pas de réponse à temps"| undecided["undecided, indécis"]
  consistent -->|"pas de réponse à temps"| undecided
  rest -->|non| error["error, erreur"]
  consistent -->|"non : le reste<br/>n’est pas essayé"| error
  reads -->|"non : rien d’autre<br/>n’est essayé"| error
```

Dans deux cas, ne pas trouver n’est pas une erreur : une assertion mise en défaut [attend le propriétaire](#une-assertion-mise-en-défaut) tant qu’une question à son sujet est ouverte et un prédicat dont Alloy [ne peut chercher les valeurs](#les-vérifications) reçoit une note.

| Pour savoir | Lire |
|---|---|
| ce que peut contenir un `CONCEPT.als` | [Le fichier](#le-fichier), [la phrase d’une assertion](#la-phrase-dune-assertion), [les actions, sur deux moments](#les-actions-sur-deux-moments) |
| ce qui est vérifié et à quelle étendue | [Les vérifications](#les-vérifications) |
| ce que dit une ligne de `check` | [Comment s’écrit un constat](#comment-sécrit-un-constat), [une assertion mise en défaut](#une-assertion-mise-en-défaut), [pas de verdict](#pas-de-verdict) |
| comment énoncer ce que tiennent plusieurs concepts | [Les assertions entre concepts](#les-assertions-entre-concepts) |
| ce qui s’exécute et ce qui est conservé | [Le solveur](#le-solveur), [le cache](#le-cache) |
| ce que vaut une assertion qui tient | [Ce que vaut une assertion](../why/what-a-claim-is-worth.md) |

Voici les assertions du concept *Order*, la commande que l’on passe et que l’on paie, dont la notice se trouve en entier dans [La notice d’un concept](entry.md) :

```alloy
sig Item {}
abstract sig Payment {}
one sig Card, Voucher extends Payment {}
sig Order { items: some Item }

-- What is known at one moment.
sig State { placed: set Order, payment: Order -> lone Payment }

pred place[pre, post: State, o: Order] {
  o not in pre.placed
  post.placed = pre.placed + o and post.payment = pre.payment
}
pred pay[pre, post: State, o: Order, p: Payment] {
  o in pre.placed and no pre.payment[o]
  post.placed = pre.placed and post.payment = pre.payment ++ o -> p
}
-- Any action of the concept.
pred step[pre, post: State] {
  (some o: Order | place[pre, post, o]) or (some o: Order, p: Payment | pay[pre, post, o, p])
}

-- "An order is paid once."
assert PaidOnce {
  all pre, post: State, o: Order |
    step[pre, post] and some pre.payment[o] implies post.payment[o] = pre.payment[o]
}
check PaidOnce for 4

-- "After an order is placed and paid for, whoever asks later is told what was paid for it"
run Story {
  some disj a, b, c: State, o: Order | place[a, b, o] and pay[b, c, o, Voucher]
} for 4
```

## Le fichier

- Le fichier est écrit pour Alloy 6.2, à raison d’un module par concept. Il n’ouvre aucun autre fichier du projet, ce que seul fait [`TIES.als`](#les-assertions-entre-concepts) : Alloy le lit seul, de sorte que seuls peuvent être ouverts les modules de la bibliothèque propre à Alloy, tels que `util/ordering`. Des assertions qui ouvrent un fichier trouvé ailleurs sur le disque sont refusées.
- Une ligne finit à `\n` ou à `\r\n`. Un retour chariot seul est une erreur, pour laquelle Alloy n’est pas nécessaire : pour Alloy, il finit une ligne et donc un commentaire, mais non pour qui lit le fichier. Il en va de même de U+0085, U+2028 et U+2029, les autres séparateurs de lignes, auxquels Alloy compte une ligne de plus que la plupart des éditeurs.
- Chaque `run` et chaque `check` du fichier est une assertion. Un `run` attend une instance, un `check` l’absence de contre-exemple<sup>[📚](../lexicon.md#contre-exemple "counterexample")</sup> ; `expect 0` et `expect 1` en disposent autrement.
- Une assertion porte le nom de sa commande : `PaidOnce` pour `check PaidOnce`, `Again` pour `Again: check PaidOnce`, `Story` pour `run Story { ... }`. Une commande sans nom, `check { ... }`, est vérifiée comme toute autre, mais personne ne peut poser de question sur elle en la nommant.
- Plusieurs commandes peuvent énoncer une même assertion, telles `check PaidOnce for 4` et `check PaidOnce for 8`. Elle est mise en défaut quand l’une d’elles la met en défaut ; sinon, elle n’a [pas de verdict](#pas-de-verdict) tant que l’une d’elles n’en a pas.
- Un bloc `assert` qu’aucune commande ne vérifie est une erreur : il n’a jamais été soumis à Alloy et passerait pour un bloc qui a tenu.
- Là où un `CONCEPT.proposed.als` attend l’[acceptation](acceptance.md) du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>, ce sont ses assertions qui sont vérifiées.

## La phrase d’une assertion

Une assertion cite la phrase de la notice qu’elle énonce, dans les lignes de commentaire placées juste au-dessus d’elle : au-dessus du bloc `assert` que nomme un `check`, sinon au-dessus de la commande.

- Les lignes de commentaire sont celles qui commencent par `--` ou `//` et qui touchent la déclaration, sans ligne vide ni autre texte dans l’intervalle. Un commentaire en bloc, `/* ... */`, ne contient aucune citation.
- La citation va du premier guillemet double de ces lignes au dernier. Les marques du commentaire sont ôtées et les lignes jointes par une espace, de sorte qu’une longue phrase peut se répartir sur plusieurs lignes. Les guillemets doubles à l’intérieur de la phrase lui appartiennent.
- Une assertion cite une seule phrase.

La phrase doit figurer dans la notice, [par ses mots](entry.md#les-phrases). Quand elle n’y figure pas, les assertions et la notice ont dérivé<sup>[📚](../lexicon.md#dérive "drift")</sup> loin l’une de l’autre, ce qui est une erreur :

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid only once.", which src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

Quand elle ne manque qu’à une notice [proposée](acceptance.md), c’est une note, afin qu’une réponse du propriétaire ne fasse rien échouer : la proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> change la phrase et il revient à `CONCEPT.proposed.als` d’énoncer la nouvelle. Un `check` qui ne cite rien reçoit aussi une note :

```console
note: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid once.", which src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## Les actions, sur deux moments

Les assertions sont statiques : elles ne connaissent pas le temps. Une action est un prédicat sur deux moments, l’état qui la précède et l’état qui la suit, comme le sont `place` et `pay` ci-dessus. `pre` et `post` sont de bons noms pour eux, puisque Alloy 6 se réserve `before`, `after` et le prime.

- Ce qui reste vrai quoi qu’il arrive s’énonce sur n’importe quelle action, `step` ci-dessus, et non sur une seule.
- Un principe de fonctionnement (*Operational principle*) est un `run` de quelques moments nommés, `Story` ci-dessus.
- Une relation change par `++`, qui remplace une valeur. Sous un champ qui est `lone`, `+` rendrait une seconde valeur impossible au lieu de fautive et l’assertion tiendrait à vide.
- `var`, le prime et les opérateurs du temps, `always`, `eventually`, `after`, `before`, `historically`, `once`, `until`, `releases`, `since`, `triggered` et `;`, sont des erreurs, chacune avec sa ligne, où qu’ils se trouvent. Alloy admet ces opérateurs sans aucun `var`, là où ils ne veulent pas dire ce qu’entendait leur auteur. Les assertions de ce fichier ne sont alors pas vérifiées.

```console
error: claim: src/order/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## Les vérifications

Outre les assertions propres au fichier, four-loops tire quatre vérifications<sup>[📚](../lexicon.md#vérification "check")</sup> de ses déclarations. Personne ne les écrit.

| Vérification | Sujet | Réussit quand | Exécutions |
|---|---|---|---|
| consistent (cohérent) | l’ensemble des assertions | une instance satisfait tous les faits | une ; quand aucune ne tient dans l’étendue, une de plus à `confirm_scope` ; quand il n’y en a pas là non plus, une ou deux pour chaque fait, aux mêmes étendues, afin de trouver ceux qui se contredisent |
| not vacuous (non vide) | chaque signature qui peut être vide, chaque champ, chaque fonction sans paramètres | il est non vide dans quelque instance | une pour tous ; une par sujet seulement quand celle-là ne trouve rien |
| | chaque prédicat à paramètres qu’aucun `run` ne nomme | des valeurs le satisfont | une par prédicat |
| distinct (distinct) | chaque paire de champs, de fonctions sans paramètres ou de signatures de sous-ensemble du même type | quelque instance leur donne des valeurs différentes | aucune pour une paire qu’une instance antérieure a distinguée ; puis une par tour, jusqu’à ce qu’aucune instance ne sépare plus aucune des paires qui restent |
| independent (indépendant) | chaque champ et l’extension de chaque signature de sous-ensemble | il peut changer tandis que tous les autres restent, hormis les champs d’une signature de sous-ensemble, qui suivent ses atomes | une par sujet |
| asserted (énoncé) | chaque `run` et chaque `check` du fichier | il trouve ce qu’il attend | une pour chacun, à sa propre étendue |
| | chaque bloc `assert` qu’aucun `check` ne nomme | jamais | aucune |

- Les vérifications dérivées s’exécutent à l’étendue<sup>[📚](../lexicon.md#étendue "scope")</sup> que donnent [les réglages](settings.md), 3 par défaut. Celle qui y échoue est essayée de nouveau à `confirm_scope`, 5 par défaut, et n’échoue que si elle échoue là encore, puisqu’il peut manquer à une petite étendue les atomes qui la feraient réussir.
- L’étendue des commandes propres au fichier est prise telle qu’elle est écrite et seul un `run` montre qu’elle est trop petite. Un `check` dont l’étendue ne laisse rien à essayer, tel que `check PaidOnce for 0`, ne trouve aucun contre-exemple et réussit sans un mot.
- Une **vérification de cohérence qui échoue arrête le reste** : sans la moindre instance, tout autre verdict serait vide. Elle nomme des faits qu’aucune instance ne satisfait ensemble, à l’une ni à l’autre étendue, et dont chacun est nécessaire. Les déclarations, ainsi que les faits qui suivent l’une d’elles entre accolades, valent d’un bout à l’autre et ne sont pas nommés :

  ```console
  error: claim: src/pantry/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/pantry/CONCEPT.als:5 some Pantry; src/pantry/CONCEPT.als:6 no Pantry
  ```

  Là où aucun fait n’est nécessaire, elle finit par `the declarations alone allow none` (les déclarations à elles seules n’en permettent aucune). Quand la recherche de ces faits dépasse `timeout`, elle peut en nommer plus qu’il n’en faut ou dire `which facts conflict was not found in time` (quels faits se contredisent n’a pas été trouvé à temps).
- Un échec de *distinct* veut dire qu’une seule idée est déclarée deux fois : gardez l’une des deux déclarations.
- **Une action qui ne peut jamais se produire** fait tenir à vide toute assertion qui porte sur elle ; c’est pourquoi un prédicat est vérifié lui aussi. Celui que nomme un `run`, comme le fait `run pay for 6`, est laissé à cette commande et à son étendue : une histoire en six moments ne tient pas dans cinq. Un prédicat dont un `run` ne fait que se servir dans son bloc n’est pas nommé par lui. Pour dire à dessein qu’un prédicat ne peut jamais être satisfait, écrivez `run <name> expect 0`.
- Alloy ne peut chercher les valeurs de certains prédicats dont un `check` peut se servir, tel celui qui quantifie sur des ensembles. Une note nomme alors le prédicat et donne la raison d’Alloy ; toutes les autres vérifications se poursuivent et rien n’échoue.
- Un succès d’*independent* veut dire que **rien n’a montré le sujet dérivable** : un sujet qu’un fait ne fixe qu’au-delà des étendues peut encore réussir. Un échec veut dire que les autres déclarations fixent le sujet : il a sa place dans une fonction, ou bien le fait qui le fixe en dit trop. Chaque atome de `sig Reserved in Item { to: one Shopper }` a un acheteur, ce qui ne fixe rien : un article est réservé, ou ne l’est plus, en même temps que son `to`.

## Comment s’écrit un constat

Une vérification qui échoue est une erreur, une vérification sans verdict une note. Après le chemin, puis la ligne quand il s’agit d’une assertion ou d’un prédicat, viennent la vérification, son sujet et ce qui a été trouvé :

```console
error: claim: src/order/CONCEPT.als:9: not vacuous: place: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run place expect 0` says so
```

Des assertions qu’Alloy refuse, parce que leur syntaxe est fautive ou parce qu’une commande demande ce qu’Alloy ne peut exécuter, font une seule erreur, qui contient la ligne et la colonne que donne Alloy ; aucune vérification de ce fichier n’a alors de verdict :

```console
error: claim: src/order/CONCEPT.als:4:25: The name "Itme" cannot be found.
```

Un module qui n’est pas dans la bibliothèque propre à Alloy est refusé à la ligne qui l’ouvre, sous le nom qui s’y trouve :

```console
error: claim: src/pantry/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `delivery` is not one of them
```

Là où un message d’Alloy nomme le fichier, il donne le chemin des assertions depuis la racine du projet.

Là où un mot qu’Alloy se réserve, tel que `since`, `set` ou `open`, tient lieu de nom, le constat nomme ce mot avant de donner le message d’Alloy, qui dit seulement quels signes pourraient se trouver là :

```console
error: claim: src/delivery/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

Un retour chariot seul est une erreur aussi, de même qu’un autre séparateur de lignes, à la ligne et à la colonne où un lecteur le trouve :

```console
error: claim: src/pantry/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/delivery/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

Ce qu’Alloy trouve étrange dans des assertions qu’il admet est une note, dans ses propres mots, avec l’endroit qu’il donne : une variable dont rien ne se sert ou un terme qui est toujours vide. Ici, l’état est omis devant `payment`, là où l’on entendait `s.placed.(s.payment)`. Le bloc `assert` tient, mais à vide, ce que seule dit la note :

```alloy
assert NonePlacedIsPaid { all s: State | no s.placed.payment }
check NonePlacedIsPaid for 4
```

```console
note: claim: src/order/CONCEPT.als:33:53: Alloy warns: The join operation here always yields an empty set. Left type = {this/Order} Right type = {this/State->this/Order->this/Payment}
```

Une commande sans verdict se lit ainsi :

```console
note: claim: src/order/CONCEPT.als:23: asserted: PaidOnce: undecided: a command passed its deadline of 60 s
```

## Une assertion mise en défaut

Une assertion mise en défaut montre sa phrase et le cas qui l’y met. Sans `and no pre.payment[o]` dans `pay`, une commande peut être payée deux fois :

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  pre = State$1, post = State$2, o = Order$0
  State$1: placed Order$0; payment Order$0 -> Voucher$0
  State$2: placed Order$0; payment Order$0 -> Card$0
  Order$0: items Item$0
  State$0: placed nothing; payment nothing
  Item$0, Card$0, Voucher$0
  four-loops question ask <id> --claim order.PaidOnce
```

- La première ligne nomme le bloc `assert`, ou le `run`, par sa ligne.
- Viennent ensuite les variables de l’assertion, avec leurs valeurs. Un bloc `assert` qui commence par `some` n’en a aucune à montrer ; cette ligne est alors omise. Plusieurs valeurs, ou aucune, se mettent entre accolades : `{Order$0, Order$1}`.
- Vient ensuite, dans le même ordre, une ligne pour chaque atome que nomme une variable : ses signatures de sous-ensemble, `in Reserved`, puis chacun de ses champs, avec `nothing` (rien) pour un champ vide. Les atomes qu’aucune variable ne nomme suivent de la même manière et, à la fin, sur une seule ligne, ceux qui n’ont ni champ ni sous-ensemble.
- Aucun atome n’est omis, puisque n’importe lequel d’entre eux peut être ce qui met l’assertion en défaut. Dans `all o: Order | lone of.o`, qui dit qu’une commande est payée une fois au plus, aucune variable ne nomme les deux paiements de la commande. Dans `all s: State - last | s.done in s.next.done`, qui dit que ce qui est fait reste fait, aucune ne nomme le moment qui suit `s`. Il se peut donc que certains atomes n’aient aucune part dans le cas : `State$0`, ici, n’est qu’un moment qu’Alloy a ajouté pour remplir l’étendue.
- La dernière ligne est la commande qui soumet le cas au propriétaire [sous la forme d’une question](questions.md#une-assertion-mise-en-défaut). Elle nomme le concept par la dernière partie de son dossier ou, là où celle-ci nomme un autre concept ou plusieurs, par le dossier entier, `src/order.PaidOnce`. Une assertion sans nom n’a pas de telle commande : la ligne dit comment la nommer.

Un `run` qui ne devrait rien trouver, `expect 0`, montre de la même manière ce qu’il a trouvé.

Un `run` qui ne trouve aucune instance n’a pas de cas à montrer. Ses lignes donnent l’étendue à laquelle rien n’a été trouvé et ce qu’il faut faire. `Story` nomme trois moments, de sorte que rien ne la satisfait `for 2` :

```console
error: claim: src/order/CONCEPT.als:30: Story breaks: "After an order is placed and paid for, whoever asks later is told what was paid for it"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.Story < case.toml
```

C’est presque toujours l’étendue qui est fautive : écrivez `for 4` ou `for 2 but 3 State`. Un `run` qui ne trouve toujours rien raconte alors une histoire que les actions interdisent. Le propriétaire n’est interrogé que lorsque lui seul peut dire si elle doit se produire ; c’est alors à vous de raconter [le cas](questions.md#une-assertion-mise-en-défaut).

Un `check` qui finit par `expect 1` dit que son bloc `assert` est faux et veut un contre-exemple. Quand il n’en trouve aucun, ses lignes le disent, comme ici pour `check PaidOnce for 4 expect 1` :

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.PaidOnce < case.toml
```

Une assertion mise en défaut est une erreur jusqu’à ce qu’une question soit posée à son sujet. Tant que cette question est ouverte, le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> la dit en attente du propriétaire et n’échoue pas à cause d’elle :

```console
awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once.", asked in order-paid-once
```

Une fois que la question a reçu sa réponse ou qu’elle est retirée, une assertion toujours mise en défaut est de nouveau une erreur.

## Les assertions entre concepts

Certaines phrases ne peuvent être tenues par un concept à lui seul. La notice de *Later*, « plus tard », pour les articles mis de côté, dit « What is brought back is as it was » (ce qui est rapporté est tel qu’il était) ; que les paniers d’un tel article soient ou non tels qu’ils étaient dépend de ce qu’en fait le code qui joint *Later* à *Basket*, le panier. Une telle phrase s’énonce dans le fichier `TIES.als`, qui tire son nom de ce qui lie les concepts entre eux, dans le dossier que [les réglages](settings.md) nomment `syncs`, à côté de ce code. Un projet a un seul fichier de cette sorte ou n’en a aucun ; un `TIES.als` qui se trouve n’importe où ailleurs n’est pas lu. Un projet [sans cloisons](settings.md#des-mots-sans-cloisons) ne nomme aucun dossier de cette sorte et n’en a donc pas. Le fichier n’attend l’acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> de personne : seules les phrases qu’il cite sont au propriétaire. Tout ce que dit cette page d’un fichier d’assertions vaut aussi pour lui, hormis ce qui suit.

- **Il ouvre les assertions des concepts**, chacun par son dossier sous `concepts`. Chaque partie de ce chemin y commence par une capitale et `_` y tient lieu de `-` : les assertions de `src/basket` s’ouvrent par `open Basket as B`, qui nomme dès lors `B/Item` leur signature `Item`, et celles de `src/kept/for-later` par `open Kept/For_later as L`. Ainsi le dossier `run` peut être ouvert, bien que `run` soit un mot qu’Alloy se réserve. Un dossier ne peut l’être là où cela ne donne pas un nom qu’Alloy admette, comme pour `int`, `string` et `2024`. De deux dossiers qui donnent un même nom, tels que `for-later` et `for_later`, un seul est ouvert, sans un mot. Un concept sans assertions n’a rien que l’on puisse ouvrir.
- Là où un `CONCEPT.proposed.als` attend le propriétaire, c’est lui que le fichier ouvre. `four-loops accept` éprouve les assertions du concept seul, `check` celles de `TIES.als` aussi.
- **Les vérifications sont les mêmes que pour toute autre assertion**, tirées de ce que déclare le fichier lui-même. Ce qu’il ouvre n’y est pas vérifié de nouveau : cela se fait avec le concept dont c’est le fichier. Les faits de ce qu’il ouvre y valent, de sorte qu’il peut être en contradiction avec l’un d’eux. Le constat nomme alors les faits de `TIES.als` qui se contredisent ou, là où aucun d’eux n’y est nécessaire, dit en quel autre endroit chercher :

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **La phrase d’une assertion figure dans la notice de quelque concept** et rien ne dit dans laquelle. Celle qu’aucune notice ne contient est une erreur, celle que change seulement une proposition est une note :

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it was.", which src/later/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **Une assertion mise en défaut est une erreur jusqu’à ce qu’elle tienne.** Aucune question n’est posée à son sujet, puisque le code qui joint les concepts peut être faux là où chaque notice est juste : `question ask --claim` ne prend que les assertions d’un concept. Le cas montre les choses de chaque concept, sous le nom par lequel l’ouvre le fichier, et sa dernière ligne dit où regarder :

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
    a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
    B/State$2: holds B/Basket$0 -> B/Item$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- Un `run` qui ne trouve rien n’a pas de cas et n’accuse aucun code. Son étendue est peut-être trop petite. Là où il omet ce que fait le code, pour montrer qu’une promesse est alors rompue, c’est que rien dans le fichier n’a besoin de ce qui a été omis :

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- Ce qu’il ne peut ouvrir est refusé, avec les noms de ce qu’il peut ouvrir. Un mot qui a disparu des assertions d’un concept est une erreur à la ligne de `TIES.als` qui s’en sert ; des assertions qu’Alloy refuse sont une erreur de leur concept, ainsi que de `TIES.als` là où il les ouvre :

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Basket`, `Later` and those of Alloy's own library, and `later` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "L/set_aside" cannot be found.
  error: claim: src/syncs/TIES.als: in `Later`, which it opens: The name "Itme" cannot be found.
  ```

Rien ne compare le fichier au code dont il parle : à qui change ce code de changer aussi le fichier. [La manière d’en écrire un](../how-to/state-a-claim.md#énoncer-ce-que-plusieurs-concepts-gardent-ensemble) est montrée sur *Basket* et *Later*.

## Pas de verdict

Certaines assertions ne tiennent ni ne sont mises en défaut : le contrôle dit alors `undecided` (indécis) et [son code de sortie](commands.md#codes-de-sortie) est 3 quand il ne trouve aucune erreur.

- Une commande a dépassé son délai, `timeout` dans [les réglages](settings.md). Les autres commandes s’exécutent encore, à moins que ce ne soit celle de la vérification *consistent*, qui met fin aux autres ; après la quatrième qui le dépasse, four-loops abandonne le fichier et le dit à la place de ses verdicts. Les autres concepts n’en sont pas moins vérifiés.
- Java s’est arrêté avant d’avoir répondu. La note cite les dernières lignes qu’il a écrites.
- Il n’y a pas d’Alloy à interroger : pas de jar d’Alloy 6.2, pas de Java, ou un dossier du solveur optimisé qui n’en est pas un ([environnement](environment.md)).

## Le solveur

- Alloy s’exécute dans une seule JVM pour tous les fichiers qu’il faut vérifier, l’un après l’autre ; seule une commande qui a dépassé son délai, ou une mémoire pleine, fait que four-loops la relance. La ligne `claims:` de `check --fresh` nomme le solveur qui a servi et dit si sa bibliothèque native était optimisée ([Accélérer Alloy](../how-to/speed-up-alloy.md)). Quand le solveur des réglages ne se charge pas, SAT4J, plus lent, s’exécute à sa place et une note le dit.
- Les bornes symboliques de Pardinus, qu’Alloy 6.2 ajoute à chaque champ et dont le coût croît comme le carré du nombre des relations, sont désactivées ([Pourquoi Alloy est lent, ou rapide](../why/why-alloy-is-slow-or-fast.md)).

## Le cache

Les verdicts sur un fichier sont conservés dans [le cache de l’utilisateur](environment.md), sous une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> de tout ce qui en décide : le texte des assertions, les réglages, le code des vérifications, le jar et le solveur ; pour `TIES.als`, en outre, les assertions des concepts qu’il nomme. Ils contiennent des lignes et aucun chemin, de sorte qu’un même texte a les mêmes verdicts où qu’il se trouve. Un contrôle où rien de tout cela n’a changé ne lance aucune JVM, dans quelque arbre de travail ou clone que ce soit. `four-loops check --fresh` interroge Alloy de nouveau. Les verdicts sur un fichier ne sont pas conservés quand une commande qui a dépassé son délai en a fait manquer un, ni quand la recherche des faits qui se contredisent s’est arrêtée à son délai, ni quand SAT4J s’est exécuté à la place du solveur que nomment les réglages.

<!-- translates e9eb763f5fb1196d409bbd386c3aa40441c12c46 -->
