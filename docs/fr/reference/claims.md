# Les assertions d’un concept

Une assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> énonce en Alloy une phrase d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup>, afin qu’un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> puisse chercher à la mettre en défaut. Les assertions d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> forment le fichier `CONCEPT.als` de son dossier, à côté de sa [notice](entry.md) ; un concept peut n’en avoir aucune. [`four-loops check`](commands.md#check) les vérifie. Une phrase que plusieurs concepts garantissent ensemble s’énonce dans un autre fichier, `TIES.als`, que décrivent [les assertions entre concepts](#les-assertions-entre-concepts).

```mermaid
flowchart LR
  file["CONCEPT.als"] --> reads{"Alloy le lit et<br/>il ne contient aucun<br/>mot temporel"}
  reads -->|oui| consistent{"une instance<br/>satisfait<br/>tous les faits"}
  consistent -->|oui| rest{"chaque autre<br/>vérification trouve<br/>ce qu’elle cherche"}
  rest -->|oui| pass["passed, réussi"]
  rest -->|"pas de réponse à temps"| undecided["undecided, indécis"]
  consistent -->|"pas de réponse à temps"| undecided
  rest -->|non| error["error, erreur"]
  consistent -->|"non : le reste<br/>n’est pas tenté"| error
  reads -->|"non : rien d’autre<br/>n’est tenté"| error
```

Dans deux cas, une vérification qui ne trouve pas ce qu’elle cherche n’est pas une erreur : une assertion mise en défaut [attend le propriétaire](#une-assertion-mise-en-défaut) tant qu’une question à son sujet est ouverte, tandis qu’un prédicat dont Alloy [ne peut chercher les valeurs](#les-vérifications) donne lieu à une note.

| Pour savoir | Lire |
|---|---|
| ce que peut contenir un `CONCEPT.als` | [Le fichier](#le-fichier), [la phrase d’une assertion](#la-phrase-dune-assertion), [les actions, d’un moment à l’autre](#les-actions-dun-moment-à-lautre) |
| ce qui est vérifié et à quelle étendue | [Les vérifications](#les-vérifications) |
| ce que dit une ligne de `check` | [Comment s’écrit un constat](#comment-sécrit-un-constat), [une assertion mise en défaut](#une-assertion-mise-en-défaut), [pas de verdict](#pas-de-verdict) |
| comment énoncer ce que garantissent plusieurs concepts | [Les assertions entre concepts](#les-assertions-entre-concepts) |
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

- Le fichier est écrit pour Alloy 6.2, à raison d’un module par concept. Il n’ouvre aucun autre fichier du projet, ce qui n’est permis qu’à [`TIES.als`](#les-assertions-entre-concepts) : Alloy le lit isolément, de sorte que l’on ne peut y ouvrir que les modules de la bibliothèque d’Alloy, tels que `util/ordering`. Les assertions qui ouvrent un fichier situé ailleurs sur le disque sont refusées.
- Une ligne se termine par `\n` ou par `\r\n`. Un retour chariot isolé est une erreur, qui se constate même sans Alloy : aux yeux d’Alloy, il termine la ligne et donc le commentaire, mais non aux yeux de qui lit le fichier. Il en va de même de U+0085, U+2028 et U+2029, les autres séparateurs de lignes, où Alloy compte une ligne de plus que la plupart des éditeurs.
- Chaque `run` et chaque `check` du fichier est une assertion. Un `run` attend une instance, un `check` l’absence de contre-exemple<sup>[📚](../lexicon.md#contre-exemple "counterexample")</sup> ; `expect 0` et `expect 1` en disposent autrement.
- Une assertion porte le nom de sa commande : `PaidOnce` pour `check PaidOnce`, `Again` pour `Again: check PaidOnce`, `Story` pour `run Story { ... }`. Une commande sans nom, `check { ... }`, est vérifiée comme toute autre, mais on ne peut, faute de nom, poser de question à son sujet.
- Plusieurs commandes peuvent énoncer une même assertion, telles `check PaidOnce for 4` et `check PaidOnce for 8`. Il suffit que l’une d’elles la mette en défaut pour qu’elle le soit ; sinon, elle n’a [pas de verdict](#pas-de-verdict) tant que l’une d’elles n’en a pas.
- Un bloc `assert` qu’aucune commande ne vérifie est une erreur : il n’a jamais été soumis à Alloy et passerait pour avoir tenu.
- Lorsqu’un `CONCEPT.proposed.als` attend l’[acceptation](acceptance.md) du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>, ce sont les assertions de ce fichier que l’on vérifie.

## La phrase d’une assertion

Une assertion cite la phrase de la notice qu’elle énonce, dans les lignes de commentaire placées juste au-dessus d’elle : au-dessus du bloc `assert` que nomme un `check`, sinon au-dessus de la commande.

- Les lignes de commentaire sont celles qui commencent par `--` ou `//` et qui précèdent immédiatement la déclaration, sans ligne vide ni autre texte dans l’intervalle. Un commentaire en bloc, `/* ... */`, ne vaut jamais citation.
- La citation va du premier guillemet double de ces lignes au dernier. On ôte les marques du commentaire et l’on joint les lignes par une espace, de sorte qu’une longue phrase peut courir sur plusieurs lignes. Les guillemets doubles placés à l’intérieur de la phrase en font partie.
- Une assertion ne cite qu’une phrase.

La phrase doit figurer dans la notice, [mot pour mot](entry.md#les-phrases). Quand elle n’y figure pas, les assertions et la notice ont dérivé<sup>[📚](../lexicon.md#dérive "drift")</sup> chacune de son côté, ce qui est une erreur :

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid only once.", which src/order/CONCEPT.md does not hold: the claims and the entry have drifted apart
```

Quand elle ne manque qu’à une notice [proposée](acceptance.md), ce n’est qu’une note, afin qu’une réponse du propriétaire ne fasse rien échouer : la proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> change la phrase et il revient à `CONCEPT.proposed.als` d’énoncer la nouvelle. Un `check` qui ne cite rien donne lieu, lui aussi, à une note :

```console
note: claim: src/order/CONCEPT.als:23: PaidOnce states "An order is paid once.", which src/order/CONCEPT.proposed.md changes: state the new sentence in CONCEPT.proposed.als
note: claim: src/order/CONCEPT.als:23: PaidOnce quotes no sentence: quote, in the comment above it, the one that it states
```

## Les actions, d’un moment à l’autre

Les assertions sont statiques : elles ignorent le temps. Une action, telle `place` ou `pay` ci-dessus, est un prédicat sur deux moments, l’état qui la précède et celui qui la suit. Les noms `pre` et `post` conviennent à ces deux états, puisque Alloy 6 se réserve `before`, `after` et le prime.

- Ce qui reste vrai quoi qu’il arrive s’énonce pour toute action, `step` ci-dessus, et non pour une seule.
- Un principe de fonctionnement (*Operational principle*) s’énonce par un `run` sur quelques moments nommés, `Story` ci-dessus.
- On change une relation par `++`, qui remplace une valeur. Dans un champ `lone`, `+` rendrait une seconde valeur non pas fautive, mais impossible, de sorte que l’assertion tiendrait à vide.
- `var`, le prime et les opérateurs temporels, `always`, `eventually`, `after`, `before`, `historically`, `once`, `until`, `releases`, `since`, `triggered` et `;`, sont des erreurs où qu’ils se trouvent, chacune signalée à sa ligne. Alloy admet ces opérateurs même sans `var`, alors qu’ils n’ont plus le sens que l’auteur leur prêtait. Quand il s’en trouve, les assertions du fichier ne sont pas vérifiées.

```console
error: claim: src/order/CONCEPT.als:14: static: `after`: claims know no time: state an action as a predicate over two moments, `pred act[pre, post: State, ...]`
```

## Les vérifications

Aux assertions du fichier, four-loops ajoute quatre vérifications<sup>[📚](../lexicon.md#vérification "check")</sup>, que personne n’écrit et qu’il tire des déclarations.

| Vérification | Sujet | Réussit quand | Exécutions |
|---|---|---|---|
| consistent (cohérent) | l’ensemble des assertions | une instance satisfait tous les faits | une ; quand aucune instance ne tient dans l’étendue, une de plus à `confirm_scope` ; quand il n’y en a pas là non plus, une ou deux par fait, aux mêmes étendues, pour trouver ceux qui se contredisent |
| not vacuous (non vide) | chaque signature qui peut être vide, chaque champ, chaque fonction sans paramètres | une instance au moins ne le laisse pas vide | une pour tous ; une par sujet, seulement quand la première ne trouve rien |
| | chaque prédicat à paramètres qu’aucun `run` ne nomme | des valeurs le satisfont | une par prédicat |
| distinct (distinct) | chaque paire de champs, de fonctions sans paramètres ou de signatures de sous-ensemble du même type | une instance au moins leur donne des valeurs différentes | aucune pour une paire qu’une instance antérieure a distinguée ; puis une par tour, jusqu’à ce qu’aucune instance ne distingue plus aucune des paires restantes |
| independent (indépendant) | chaque champ et l’extension de chaque signature de sous-ensemble | il peut changer sans qu’aucun autre change, hormis les champs d’une signature de sous-ensemble, qui suivent ses atomes | une par sujet |
| asserted (énoncé) | chaque `run` et chaque `check` du fichier | il trouve ce qu’il attend | une pour chacun, à sa propre étendue |
| | chaque bloc `assert` qu’aucun `check` ne nomme | jamais | aucune |

- Les vérifications dérivées s’exécutent à l’étendue<sup>[📚](../lexicon.md#étendue "scope")</sup> que fixent [les réglages](settings.md), 3 par défaut. Celle qui y échoue est reprise à `confirm_scope`, 5 par défaut, et ne compte pour un échec que si elle échoue encore, car il peut manquer à une petite étendue les atomes qui la feraient réussir.
- L’étendue des commandes du fichier est prise telle qu’elle est écrite et seul un `run` révèle qu’elle est trop petite. Un `check` dont l’étendue ne laisse rien à examiner, tel que `check PaidOnce for 0`, ne trouve aucun contre-exemple et réussit sans un mot.
- Une **vérification de cohérence qui échoue arrête le reste** : sans la moindre instance, tout autre verdict serait vide. Elle nomme des faits qu’aucune instance ne satisfait ensemble, ni à l’une ni à l’autre étendue, et dont aucun n’est de trop. Les déclarations, ainsi que les faits qui suivent l’une d’elles entre accolades, valent toujours et ne sont pas nommés :

  ```console
  error: claim: src/pantry/CONCEPT.als: consistent: the claims: no instance satisfies every fact up to scope 5; with the declarations, these conflict: src/pantry/CONCEPT.als:5 some Pantry; src/pantry/CONCEPT.als:6 no Pantry
  ```

  Quand la contradiction n’exige aucun fait, le constat se termine par `the declarations alone allow none` (les déclarations à elles seules n’en admettent aucune). Quand la recherche de ces faits dépasse `timeout`, elle peut en nommer plus qu’il n’en faut ou dire `which facts conflict was not found in time` (on n’a pas trouvé à temps quels faits se contredisent).
- Un échec de *distinct* signifie qu’une même idée est déclarée deux fois : ne gardez qu’une des deux déclarations.
- **Une action qui ne peut jamais se produire** fait tenir à vide toute assertion qui porte sur elle ; c’est pourquoi les prédicats sont vérifiés, eux aussi. Celui que nomme un `run`, tel `pay` dans `run pay for 6`, relève de cette commande et de son étendue : un récit en six moments ne tient pas en cinq. Un `run` ne nomme pas le prédicat dont il ne se sert que dans son bloc. Pour signaler que c’est à dessein qu’un prédicat ne peut jamais être satisfait, écrivez `run <name> expect 0`.
- Il est des prédicats dont un `check` peut se servir, mais dont Alloy ne peut chercher les valeurs, tels ceux qui quantifient sur des ensembles. Une note nomme alors le prédicat et rapporte la raison que donne Alloy ; toutes les autres vérifications se poursuivent et rien n’échoue.
- Un succès d’*independent* signifie que **rien n’a montré que le sujet se déduise du reste** : un sujet qu’un fait ne fixe qu’au-delà des étendues peut tout de même réussir. Un échec signifie que les autres déclarations fixent le sujet : sa place est dans une fonction, ou bien le fait qui le fixe en dit trop. Chaque atome de `sig Reserved in Item { to: one Shopper }` a un acheteur, ce qui ne fixe rien : un article est réservé, ou ne l’est plus, en même temps que son `to`.

## Comment s’écrit un constat

Une vérification qui échoue est une erreur, une vérification sans verdict une note. Après le chemin, puis la ligne quand il s’agit d’une assertion ou d’un prédicat, viennent la vérification, son sujet et ce qu’elle a trouvé :

```console
error: claim: src/order/CONCEPT.als:9: not vacuous: place: nothing satisfies it up to scope 5, so that every claim about it holds for nothing; where that is meant, `run place expect 0` says so
```

Quand Alloy refuse des assertions, parce que leur syntaxe est fautive ou qu’une commande demande ce qu’il ne peut exécuter, une seule erreur le signale, avec la ligne et la colonne qu’il donne ; aucune vérification de ce fichier n’a alors de verdict :

```console
error: claim: src/order/CONCEPT.als:4:25: The name "Itme" cannot be found.
```

Un module étranger à la bibliothèque d’Alloy est refusé à la ligne qui l’ouvre, sous le nom qu’il y porte :

```console
error: claim: src/pantry/CONCEPT.als:1:1: claims open no module but those of Alloy's own library, and `delivery` is not one of them
```

Quand un message d’Alloy nomme le fichier, c’est par le chemin des assertions depuis la racine du projet.

Quand un mot qu’Alloy se réserve, tel que `since`, `set` ou `open`, est employé comme nom, le constat nomme ce mot avant de donner le message d’Alloy, lequel dit seulement quels signes étaient possibles à cet endroit :

```console
error: claim: src/delivery/CONCEPT.als:4:12: `since` is a word that Alloy keeps for itself: choose another name. Alloy says: There are 1 possible tokens that can appear here: }
```

Un retour chariot isolé est aussi une erreur, de même que tout autre séparateur de lignes, signalée à la ligne et à la colonne où un lecteur le trouve :

```console
error: claim: src/pantry/CONCEPT.als:2:10: a carriage return alone, where Alloy ends the line: write a newline, or remove it
error: claim: src/delivery/CONCEPT.als:7:18: the character U+2028, where Alloy ends the line: write a newline, or remove it
```

Ce qu’Alloy juge étrange dans des assertions qu’il admet donne lieu à une note, qui reprend ses termes et l’endroit qu’il indique : une variable que rien n’emploie ou un terme toujours vide. Ici, l’état est omis devant `payment`, alors que l’on voulait écrire `s.placed.(s.payment)`. Le bloc `assert` tient, mais à vide, et seule la note le dit :

```alloy
assert NonePlacedIsPaid { all s: State | no s.placed.payment }
check NonePlacedIsPaid for 4
```

```console
note: claim: src/order/CONCEPT.als:33:53: Alloy warns: The join operation here always yields an empty set. Left type = {this/Order} Right type = {this/State->this/Order->this/Payment}
```

Une commande sans verdict est signalée ainsi :

```console
note: claim: src/order/CONCEPT.als:23: asserted: PaidOnce: undecided: a command passed its deadline of 60 s
```

## Une assertion mise en défaut

D’une assertion mise en défaut, le constat donne la phrase et le cas qui l’y met. Sans `and no pre.payment[o]` dans `pay`, une commande peut être payée deux fois :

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

- La première ligne désigne le bloc `assert`, ou le `run`, par son numéro de ligne.
- Viennent ensuite les variables de l’assertion, avec leurs valeurs. Un bloc `assert` qui commence par `some` n’en a aucune à montrer ; cette ligne est alors omise. Plusieurs valeurs, ou aucune, se mettent entre accolades : `{Order$0, Order$1}`.
- Vient ensuite, dans le même ordre, une ligne pour chaque atome que nomme une variable : ses signatures de sous-ensemble, `in Reserved`, puis chacun de ses champs, avec `nothing` (rien) pour un champ vide. Les atomes qu’aucune variable ne nomme suivent de la même manière et, en dernier lieu, sur une seule ligne, ceux qui n’ont ni champ ni sous-ensemble.
- Aucun atome n’est omis, puisque la mise en défaut peut venir de n’importe lequel d’entre eux. Dans `all o: Order | lone of.o`, qui dit qu’une commande est payée une fois au plus, aucune variable ne nomme les deux paiements de la commande. Dans `all s: State - last | s.done in s.next.done`, qui dit que ce qui est fait reste fait, aucune ne nomme le moment qui suit `s`. Il se peut donc que certains atomes ne soient pour rien dans le cas : `State$0`, ici, n’est qu’un moment qu’Alloy a ajouté pour remplir l’étendue.
- La dernière ligne est la commande qui soumet le cas au propriétaire [sous la forme d’une question](questions.md#une-assertion-mise-en-défaut). Elle nomme le concept par la dernière partie de son dossier ou, quand celle-ci désigne un autre concept ou en désigne plusieurs, par le dossier entier, `src/order.PaidOnce`. Pour une assertion sans nom, cette commande manque : la ligne dit comment nommer l’assertion.

Un `run` qui ne devrait rien trouver, `expect 0`, montre de la même manière ce qu’il a trouvé.

Un `run` qui ne trouve aucune instance n’a pas de cas à montrer. Ses lignes disent à quelle étendue il n’a rien trouvé et ce qu’il faut faire. `Story` nomme trois moments, de sorte que rien ne la satisfait `for 2` :

```console
error: claim: src/order/CONCEPT.als:30: Story breaks: "After an order is placed and paid for, whoever asks later is told what was paid for it"
  nothing satisfies it at its scope, `for 2`
  raise the scope, to at least one atom for each moment that it names, or mend the action that forbids one of its steps
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.Story < case.toml
```

C’est presque toujours l’étendue qui est fautive : écrivez `for 4` ou `for 2 but 3 State`. Si le `run` ne trouve toujours rien, c’est que les actions interdisent ce qu’il énonce. On n’interroge le propriétaire que lorsque lui seul peut dire si cela doit se produire ; c’est alors à vous d’exposer [le cas](questions.md#une-assertion-mise-en-défaut).

Un `check` qui se termine par `expect 1` pose que son bloc `assert` est faux et attend un contre-exemple. Quand il n’en trouve aucun, ses lignes le disent, comme ici pour `check PaidOnce for 4 expect 1` :

```console
error: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once."
  the assertion holds at its scope, `for 4`, where a counterexample was expected
  remove `expect 1`, or mend the assertion
  to ask the owner instead, write the case and its two endings in case.toml: four-loops question ask <id> --claim order.PaidOnce < case.toml
```

Une assertion mise en défaut est une erreur jusqu’à ce qu’une question soit posée à son sujet. Tant que cette question est ouverte, le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> dit l’assertion en attente du propriétaire et n’échoue pas pour autant :

```console
awaiting the owner: claim: src/order/CONCEPT.als:23: PaidOnce breaks: "An order is paid once.", asked in order-paid-once
```

Une fois la réponse donnée ou la question retirée, une assertion toujours mise en défaut redevient une erreur.

## Les assertions entre concepts

Il est des phrases qu’un concept ne peut garantir à lui seul. La notice de *Later*, « plus tard », pour les articles mis de côté, dit « What is brought back is as it was » (ce que l’on reprend est tel qu’il était) ; or, que les paniers d’un article mis de côté soient ou non tels qu’ils étaient, cela dépend de ce qu’en fait le code qui joint *Later* à *Basket*, le panier. Pareille phrase s’énonce dans le fichier `TIES.als`, ainsi nommé de ce qui lie les concepts entre eux, dans le dossier que [les réglages](settings.md) nomment `syncs`, à côté de ce code. Un projet en a un seul ou n’en a aucun ; un `TIES.als` placé ailleurs n’est pas lu. Un projet [sans cloisons](settings.md#des-mots-sans-cloisons) ne nomme pas de dossier `syncs` et n’a donc pas de `TIES.als`. Le fichier n’attend l’acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> de personne : seules les phrases qu’il cite relèvent du propriétaire. Tout ce que dit cette page d’un fichier d’assertions vaut aussi pour lui, sous réserve de ce qui suit.

- **Il ouvre les assertions des concepts**, chacun par son dossier sous `concepts`. Chaque partie de ce chemin y commence par une capitale et `_` y tient lieu de `-` : les assertions de `src/basket` s’ouvrent par `open Basket as B`, après quoi leur signature `Item` se nomme `B/Item`, et celles de `src/kept/for-later` par `open Kept/For_later as L`. On peut ainsi ouvrir le dossier `run`, bien que `run` soit un mot qu’Alloy se réserve. On ne peut ouvrir un dossier dont le nom, ainsi transformé, n’est pas de ceux qu’Alloy admet, comme il arrive à `int`, `string` et `2024`. De deux dossiers qui donnent un même nom, tels que `for-later` et `for_later`, un seul est ouvert, sans que rien ne le signale. Un concept sans assertions n’offre rien à ouvrir.
- Lorsqu’un `CONCEPT.proposed.als` attend le propriétaire, c’est ce fichier-là qu’ouvre `TIES.als`. `four-loops accept` n’éprouve que les assertions du concept, tandis que `check` éprouve aussi celles de `TIES.als`.
- **Les vérifications sont les mêmes que pour toute autre assertion**, tirées de ce que déclare le fichier lui-même. Ce qu’il ouvre n’y est pas vérifié de nouveau : chaque concept l’est de son côté. Les faits de ce qu’il ouvre y valent aussi, de sorte qu’il peut contredire l’un d’eux. Le constat nomme alors les faits de `TIES.als` qui se contredisent ou, quand la contradiction n’en exige aucun, dit où chercher ailleurs :

  ```console
  error: claim: src/syncs/TIES.als: consistent: the claims: no instance satisfies every fact of this file and of those that it opens up to scope 5; the declarations allow none, or a fact of what it opens
  ```

- **La phrase d’une assertion figure dans la notice de l’un des concepts**, sans que rien ne dise laquelle. Celle qu’aucune notice ne contient est une erreur, celle que seule change une proposition n’est qu’une note :

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it once was.", which no entry holds: the claims and the entries have drifted apart
  note: claim: src/syncs/TIES.als:21: AsItWas states "What is brought back is as it was.", which src/later/CONCEPT.proposed.md changes: state the new sentence in TIES.als
  ```

- **Une assertion mise en défaut est une erreur jusqu’à ce qu’elle tienne.** On ne pose aucune question à son sujet, puisque le code qui joint les concepts peut être fautif quand chaque notice est juste : `question ask --claim` n’admet que les assertions d’un concept. Le cas montre ce qui relève de chaque concept, sous le nom que le fichier lui donne en l’ouvrant, et sa dernière ligne dit où chercher :

  ```console
  error: claim: src/syncs/TIES.als:21: AsItWas breaks: "What is brought back is as it was."
    a = B/State$2, b = B/State$1, c = B/State$1, x = L/State$2, y = L/State$1, z = L/State$2, i = L/Item$2
    B/State$2: holds B/Basket$0 -> B/Item$0, ...
    ...
    look first at the code that joins these concepts, then at what this file says of that code; where the doubt is what one of them means, ask the owner about that one
  ```

- Un `run` qui ne trouve rien n’a pas de cas à montrer et ne met aucun code en cause. Son étendue est peut-être trop petite. S’il omet ce que fait le code, pour montrer qu’une promesse est alors rompue, c’est que rien dans le fichier n’a besoin de ce qu’il omet :

  ```console
  error: claim: src/syncs/TIES.als:29: WithoutLeaves breaks
    nothing satisfies it at its scope, `for 1`
    raise the scope, to at least one atom for each thing that it names; where it leaves out what the code does, to see a promise break, no promise here needs that, or something else in this file says it too
  ```

- Ce que `TIES.als` ne peut ouvrir est refusé et le constat énumère ce qu’il peut ouvrir. Un mot disparu des assertions d’un concept est une erreur à la ligne de `TIES.als` qui l’emploie ; des assertions qu’Alloy refuse sont une erreur pour leur concept et, quand `TIES.als` les ouvre, pour lui aussi :

  ```console
  error: claim: src/syncs/TIES.als:3:1: claims open no module but `Basket`, `Later` and those of Alloy's own library, and `later` is not one of them
  error: claim: src/syncs/TIES.als:31:20: The name "L/set_aside" cannot be found.
  error: claim: src/syncs/TIES.als: in `Later`, which it opens: The name "Itme" cannot be found.
  ```

Rien ne compare le fichier au code dont il parle : à qui change ce code de changer aussi le fichier. Un guide montre [comment en écrire un](../how-to/state-a-claim.md#énoncer-ce-que-plusieurs-concepts-garantissent-ensemble), sur l’exemple de *Basket* et de *Later*.

## Pas de verdict

Il est des assertions dont on ne sait si elles tiennent ou sont mises en défaut : le contrôle dit alors `undecided` (indécis) et [son code de sortie](commands.md#codes-de-sortie) est 3 quand il ne trouve aucune erreur.

- Une commande a dépassé son délai, `timeout` dans [les réglages](settings.md). Les autres commandes s’exécutent tout de même, à moins qu’il ne s’agisse de celle de la vérification *consistent*, qui met fin aux autres ; au quatrième dépassement, four-loops abandonne le fichier et le dit à la place de ses verdicts. Les autres concepts n’en sont pas moins vérifiés.
- Java s’est arrêté avant d’avoir répondu. La note cite les dernières lignes qu’il a écrites.
- Il n’y a pas d’Alloy à interroger : le jar d’Alloy 6.2 manque, Java manque, ou ce que l’on donne pour dossier du solveur optimisé n’en est pas un ([environnement](environment.md)).

## Le solveur

- Alloy s’exécute dans une seule JVM pour tous les fichiers à vérifier, l’un après l’autre ; four-loops ne la relance que si une commande a dépassé son délai ou si la mémoire est pleine. La ligne `claims:` de `check --fresh` nomme le solveur qui a servi et dit si sa bibliothèque native était optimisée ([Accélérer Alloy](../how-to/speed-up-alloy.md)). Quand le solveur que nomment les réglages ne peut être chargé, SAT4J, plus lent, prend sa place et une note le dit.
- Les bornes symboliques de Pardinus, qu’Alloy 6.2 ajoute à chaque champ et dont le coût croît comme le carré du nombre des relations, sont désactivées ([Pourquoi Alloy est lent, ou rapide](../why/why-alloy-is-slow-or-fast.md)).

## Le cache

Les verdicts sur un fichier sont conservés dans [le cache de l’utilisateur](environment.md), sous une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> de tout ce qui en décide : le texte des assertions, les réglages, le code des vérifications, le jar et le solveur ; pour `TIES.als`, en outre, les assertions des concepts qu’il nomme. Ils contiennent des numéros de ligne, mais aucun chemin, de sorte qu’un même texte a les mêmes verdicts où qu’il se trouve. Quand rien de tout cela n’a changé, un contrôle ne lance aucune JVM, dans quelque arbre de travail ou clone que ce soit. `four-loops check --fresh` interroge Alloy de nouveau. Les verdicts sur un fichier ne sont pas conservés quand il en manque un parce qu’une commande a dépassé son délai, ni quand la recherche des faits qui se contredisent s’est arrêtée au sien, ni quand SAT4J a pris la place du solveur que nomment les réglages.

<!-- translates e9eb763f5fb1196d409bbd386c3aa40441c12c46 -->
