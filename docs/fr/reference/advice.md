# Conseils sur les noms

Un conseil<sup>[📚](../lexicon.md#conseil "advice")</sup> est ce qui est dit d’un mot à un agent au moment où il nomme quelque chose. Il vient des [notices](entry.md) des concepts<sup>[📚](../lexicon.md#concept "concept")</sup>, donne le sens et jamais un nom à écrire ; il ne refuse rien.

| Quand | Il est dit à l’agent | Par |
|---|---|---|
| il demande | ce que le mot veut dire et quels noms le contiennent déjà | [`four-loops ask`](#demander) |
| sa modification a ajouté le nom d’un type, d’un module ou d’un fichier | [une remarque](#une-remarque-sur-un-nom), là où le nom contient un mot de quelque concept | [le guichet (*hook*)](hook.md#ce-qui-est-dit-à-un-outil-de-modification) |
| sa modification a ajouté un type | [les notices qui en sont le plus proches](#les-notices-les-plus-proches-dun-nouveau-type) | le guichet |
| il termine son tour | [quelles remarques demeurent](#à-la-fin-dun-tour), pour qu’il corrige chaque nom ou dise pourquoi ce nom reste | le guichet |

Les exemples ci-dessous sont ceux d’un projet qui a le concept *Order*, la commande, dont la notice<sup>[📚](../lexicon.md#notice "entry")</sup> est [l’exemple de la page sur la notice](entry.md), dans `src/order/`.

## Quels noms sont lus

Les noms sont ceux du premier niveau des sources du projet en Rust (`.rs`), en Python (`.py`) et en Clojure (`.clj`, `.cljc`, `.cljs` et `.bb`) : à la racine d’un fichier ou, en Rust, d’un module écrit dans ce fichier avec son corps.

Les sources qui sont lues dépendent de qui demande :

- [`four-loops ask`](#demander) lit toutes celles que git voit dans le projet, où qu’elles se trouvent : un projet peut loger ses concepts dans l’une de ses strates et avoir des noms qui en relèvent dans les autres, ou dans un script.
- [Le guichet](hook.md) parle d’une modification faite sous les dossiers des réglages, `concepts`, `syncs` et `shared`, ou à côté de l’un d’eux, c’est-à-dire dans les fichiers que lisent [les cloisons](walls.md#les-comptes). Il n’interroge pas git : une modification d’un fichier de ces lieux que git ignore, tel du code engendré, reçoit tout de même ce qu’il y a à dire de ses noms. Dans un projet [sans cloisons](settings.md#des-mots-sans-cloisons), il ne dit rien des noms.

| Langage | Types | Autres |
|---|---|---|
| Rust | `struct`, `enum`, `union`, `trait`, `type` | `fn`, `mod` avec un corps |
| Python | `class`, `type X = ...`, `X: TypeAlias = ...`, et `X = ...` depuis `NewType`, `TypedDict`, `NamedTuple`, `namedtuple` ou `Enum` | `def` |
| Clojure | `defrecord`, `deftype`, `defprotocol`, `defschema`, et un `def` dont le nom commence par une majuscule, contient une minuscule et n’a que des lettres et des chiffres, `OrderLine` | `defn`, `defn-`, `defmacro`, `defmulti` |

- En Python, un nom sous un décorateur, un `if` ou un `try` à la racine du fichier compte aussi.
- En Clojure, un nom sous une conditionnelle de lecture, ou dans un `do`, un `let`, un `when` ou un `with-test` à la racine du fichier, compte aussi. Une forme compte quel que soit l’espace de noms avec lequel elle est écrite : `s/defn` vaut `defn`.
- Un fichier a un nom, lui aussi : le sien, sans l’extension ; pour `mod.rs` et `__init__.py`, celui de leur dossier ; pour `main.rs` et `lib.rs`, aucun. Un `mod` sans corps est laissé au fichier qu’il nomme.
- Les noms intérieurs ne sont pas lus : les membres d’un `impl`, d’un trait ou d’une classe et ce que déclare une fonction. Ne le sont pas davantage les constantes, les variables statiques, les macros de Rust, les autres affectations de Python ni, en Clojure, les autres `def`, `defonce`, `defmethod`, les méthodes d’un protocole, `(s/def ::order ...)` et ce que définit la macro d’une bibliothèque, telle `defroutes`.
- Les tests sont laissés de côté : en Rust, un élément sous `#[cfg(test)]`, `#[test]` ou un attribut de la même sorte ; un fichier nommé `tests.rs`, `test_*.py`, `*_test.py` ou `conftest.py` ; en Clojure, un `deftest`, un fichier dont le nom s’achève par `_test` avant son extension et tout fichier d’un dossier `test/` ; dans tous les langages, tout fichier d’un dossier `tests/`.

## Quand un nom contient un mot

Un nom est découpé en mots là où sa casse change, à ses tirets bas, à ses traits d’union et autour de ses chiffres : `TransactionManager`, `transaction_manager` et `TRANSACTION_MANAGER` contiennent *transaction* et *manager*.

- **Il contient un mot** quand ce mot est l’un des siens, quelle que soit la casse, chacun des deux pouvant être au singulier ou au pluriel.
- **Il contient une locution** quand les mots de la locution s’y suivent, le dernier à l’un ou l’autre nombre.
- **Un pluriel** finit par `s` ; par `es` après `s`, `x`, `z`, `ch`, `sh` ou `o` ; ou par `ies` pour un `y`.
- **Un sigle** est un seul mot, au pluriel aussi. Placé juste devant `As` ou `Is`, il se lit donc comme un pluriel.

| Nom | Contient | Ne contient pas |
|---|---|---|
| `order_transactions` | *transaction* | |
| `TransactionManager` | *transactions* | |
| `transactional` | | *transaction*, *transactions* |
| `NotFound` | | *notes* |
| `PurchaseIDs` | *ID* | |
| `PurchaseAsText` | *purchase* | |
| `PURCHASEAsText` | *text* | *PURCHASE* |

Un concept **évite** les mots que sa notice énumère sous *Words to avoid* (mots à éviter). Il **possède** son propre nom et les mots que sa notice énumère sous *Words to use* (mots à employer).

## Demander

`four-loops ask <word or phrase>` dit ce que veut dire le mot et quels noms le contiennent déjà. Demandez avant de nommer un nouveau type ou une nouvelle fonction.

**D’abord vient une ligne pour chaque concept qui évite ou possède le mot :**

```text
*Order* (src/order/) avoids *transaction*, says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
*Order* (src/order/) owns *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice
```

**Puis viennent les noms du code qui le contiennent**, chacun avec son fichier, sa ligne, ce qu’il est et le concept dans le dossier duquel, ou [à côté duquel](walls.md#du-code-à-côté-de-son-dossier), il se trouve, s’il y en a un. Vingt au plus sont montrés, puis combien il en reste :

```text
names that hold it (methods and constants are not read):
src/order/mod.rs:12: Payment (struct, in Order)
src/report.py:3: payment_of (function)
and 14 more
```

**Quand aucun concept ni aucun nom ne contient le mot**, les notices qui en sont le plus proches suivent, trois au plus :

```text
no concept and no name holds *missing items* (methods and constants are not read), so the words are free, unless your idea is one of the concepts nearest to it:
*Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice
```

Là où aucune n’est proche, la ligne finit après la parenthèse.

**Une notice illisible**, dont les mots ne permettent de rien répondre, est nommée à la fin :

```text
src/pantry/CONCEPT.proposed.md does not read, and nothing of it is said here
```

**Un concept [seulement proposé](entry.md#un-concept-proposé-pour-la-première-fois)** reçoit une réponse de la même manière et porte une marque : son texte n’est pas encore la parole du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>, mais un nom choisi sans lui risque de devoir changer une fois que celui-ci l’aura accepté<sup>[📚](../lexicon.md#accepter "accept")</sup>. Sa ligne commence par `only proposed:` et finit par le fichier qui attend, que le concept contienne le mot ou qu’il en soit proche :

```text
only proposed: *Pantry* (src/pantry/) avoids *stock*, says *pantry*: know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
only proposed: *Pantry* (src/pantry/): know what is at home, so that nothing is bought twice; its text waits for the owner in src/pantry/CONCEPT.proposed.md
```

Une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> sur une notice qui est en place n’ajoute rien : la notice répond seule jusqu’à ce que le propriétaire accepte le nouveau texte. [Le guichet](#une-remarque-sur-un-nom) ne parle pas non plus d’une proposition.

Les mots d’une locution peuvent être donnés avec ou sans guillemets. Le code de sortie est 0 quoi qu’il soit trouvé, fût-ce rien, et 2 dans un dossier qui n’est dans aucun projet ou dont les réglages sont illisibles. Les noms des [tests](#quels-noms-sont-lus) ne sont pas montrés.

### Sans mot

`four-loops ask` seule affiche chaque [nom](#quels-noms-sont-lus) du code, pour qui cherche une seule idée sous deux noms ou deux idées sous un seul ([chercher les idées qui ont dérivé](../how-to/look-for-ideas-that-drifted.md)) :

```text
scripts/nightly.py:1 file nightly -
scripts/nightly.py:1 function order_all -
src/basket/checkout.py:1 file checkout Basket
src/basket/checkout.py:1 function check_out Basket
src/report.py:1 file report -
src/report.py:3 function payment_of -
```

Chaque ligne donne le fichier et la ligne du nom, ce qu’il est, le nom, puis le concept dans le dossier duquel, ou à côté duquel, il se trouve, ou `-` là où il n’y en a pas. Les fichiers viennent dans l’ordre de leurs chemins et les noms d’un fichier dans celui de ses lignes, le nom du fichier lui-même en premier. Tous sont montrés, si nombreux qu’ils soient. Un projet sans sources ne reçoit rien.

## Le sens qui est donné

Ce qui suit le deux-points est, dans cet ordre :

1. Ce que la puce de la notice dit du mot, pour un mot que le concept possède ; pour un mot qu’il évite, ce que dit la puce de son remplaçant, quand ce remplaçant est un mot à employer qui a un sens à lui ;
2. Sinon, la première phrase du but.

Ce que la notice dit d’un mot à éviter l’accompagne :

| Puce | Dans une remarque | Dans une réponse |
|---|---|---|
| `- transaction: say payment` | *Order* avoids *transaction* and says *payment*: | avoids *transaction*, says *payment*: |
| `- status: say payment, once the order is paid` | *Order* avoids *status* and says *payment*, once the order is paid: | avoids *status*, says *payment*, once the order is paid: |
| `- rule: a claim is to be broken, not obeyed` | *Claim* avoids *rule*: a claim is to be broken, not obeyed; *Claim*: | avoids *rule*: a claim is to be broken, not obeyed; *Claim*: |
| `- layer` | *Wall* avoids *layer*; *Wall*: | avoids *layer*; *Wall*: |

## Une remarque sur un nom

Une modification ajoute un nom quand le fichier le contient après elle et ne le contenait pas avant. Un nom que la modification déplace dans le fichier, ou qu’elle laisse, n’est pas ajouté. Le nom du fichier lui-même est ajouté quand le fichier est nouveau ou ne contenait rien auparavant. Une remarque<sup>[📚](../lexicon.md#remarque "remark")</sup> porte sur le nom d’un type, d’un module ou d’un fichier.

[Le guichet](hook.md#ce-qui-est-dit-à-un-outil-de-modification) donne les remarques une fois la modification faite et l’agent les lit à côté du résultat de celle-ci. Une modification qui n’a pas été faite n’en reçoit aucune.

Un nom qui contient un mot qu’un concept évite reçoit une remarque, en quelque dossier que se trouve son fichier :

```text
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
```

Un nom qui contient un mot qu’un concept possède en reçoit une quand son fichier se trouve dans le dossier d’un autre concept, ou dans aucun des dossiers déclarés, qui sont ceux des concepts, des synchronisations<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup> et des valeurs partagées :

```text
`CheckoutPayment` (src/basket/checkout.py): *payment* is a word of *Order*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). If it means that, it belongs in src/order/ or, for a reaction, in src/syncs/; if it means something else, choose another word.
```

Quand le mot est le nom même du concept, la remarque commence autrement et se poursuit de la même manière :

```text
`OrderReport` (src/basket/checkout.py) holds the name of the concept *Order*: ...
```

Il n’y a pas de remarque sur :

- Le nom d’une fonction, que l’on trouve tout de même en [demandant](#demander) ;
- Un mot que ne contient aucune notice ;
- Un mot qu’un concept possède, dans le dossier de ce concept même, dans le fichier voisin (`src/order.rs` pour `src/order/`), dans les synchronisations, dont les noms sont faits des mots des concepts, ou dans le dossier des valeurs partagées, où un identifiant tel qu’`OrderId` a sa place ;
- Le nom d’un fichier qui tient lieu d’un dossier déclaré : celui d’un concept, des synchronisations ou des valeurs partagées.

Un nom reçoit une remarque au plus pour chaque concept, sur le mot à éviter s’il en contient un. Des noms faits des mêmes mots, tels `session.rs` et la `Session` qu’il déclare, sont un seul nom ; de même `sessions.rs` et `Session`. Une modification reçoit trois remarques au plus, celles qui portent sur des mots à éviter d’abord.

### À la fin d’un tour

Une remarque demeure jusqu’à ce que le nom soit corrigé ou que l’agent dise pourquoi il reste. Quand l’agent termine son tour alors qu’une remarque demeure, ou s’apprête à donner sa réponse par un appel, [le guichet](hook.md#la-fin-dun-tour) le retient au travail, une fois pour chaque remarque, et demande :

```text
1 remark still stands. Rename it, or say why it stays:
`TransactionManager` (src/basket/checkout.py): *Order* avoids *transaction* and says *payment*: settle once what somebody buys and what they paid for it, so that nobody pays twice (src/order/). Keep the name only if it means something else here.
four-loops keep TransactionManager '<why it stays>'
```

Quand il y en a plusieurs, il dit `<number> remarks still stand. For each, rename it, or say why it stays:`, en donne dix au plus, puis `and <number> more`, sur lesquelles il interroge quand le tour se termine de nouveau. La commande commence par un `cd` vers le projet quand la session n’est dans aucun dossier de ce projet.

```mermaid
stateDiagram-v2
  direction LR
  [*] --> open: une remarque est donnée
  open --> mended: le nom n’y est plus
  open --> kept: quelqu’un a dit pourquoi
  open --> asked: le tour se termine,<br/>et le nom y est
  asked --> mended: le nom n’y est plus
  asked --> kept: quelqu’un a dit pourquoi
  asked --> unanswered: le tour se<br/>termine de nouveau
```

Ce qu’une remarque est devenue se lit dans son fichier, tel qu’il est à la fin du tour, en quelque arbre de travail qu’il se trouve, validé ou non. [Le journal](journal.md#ce-qui-est-consigné) le garde :

| Dans le fichier | La remarque est |
|---|---|
| le nom n’y est plus, ou le fichier non plus | *mended* (corrigée) |
| le nom y est et l’agent, ou un autre avant lui, a dit pourquoi | *kept* (gardée) |
| le nom y est et l’agent n’a pas encore été interrogé | *asked* (rappelée) et le tour continue |
| le nom y est et l’agent a déjà été interrogé | *unanswered* (sans réponse) et le tour se termine |

Seule une remarque qui a été donnée peut demeurer. Le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> ne dit rien d’un nom qu’a écrit une commande de shell ; la fin du tour non plus. Une remarque est celle de l’agent qui l’a reçue : la fin du tour de la session n’interroge pas sur ce qui a été dit à un sous-agent, lequel en est interrogé à sa propre fin. Rien n’est demandé dans un projet qui a disparu ou dont les réglages sont illisibles, ni sur un fichier qui ne peut être lu ou qui se trouve dans un autre dépôt que le dossier de la session : la remarque reste alors ouverte.

Deux méprises subsistent, puisque le fichier dit ce qu’un nom est devenu et non qui l’a fait :

- Un fichier que l’on déplace emporte ses noms hors du lieu que donne la remarque, ce qui compte aussi pour corrigé.
- Quand un arbre de travail est fusionné et retiré avant que le tour ne se termine, la remarque reste ouverte et nul n’est interrogé sur le nom qui figure désormais dans l’autre arbre.

### Dire pourquoi un nom reste

`four-loops keep <name> '<why>'` clôt toute remarque sur ce nom qui n’a pas encore de fin, dans le projet du dossier courant et dans tous ses arbres de travail. Elle affiche une ligne pour chacune :

```console
$ four-loops keep TransactionManager 'The bank calls it so.'
kept: `TransactionManager` (src/basket/checkout.py)
```

Le nom est celui que donne la remarque ; pour le nom d’un fichier, c’est celui du fichier sans son extension. Écrivez la raison entre guillemets simples : entre guillemets doubles, le shell exécuterait ce qui se trouve entre accents graves.

Une raison vaut pour de bon. Quand le nom est de nouveau ajouté au même fichier, avec le même mot du même concept, la modification reçoit de nouveau la remarque, mais la fin du tour ne demande rien et le journal<sup>[📚](../lexicon.md#journal "journal")</sup> dit une fois de plus que la remarque a été gardée, avec la même raison.

La commande ne regarde pas le fichier : une remarque sur un nom qui a été retiré entre-temps, et qui n’a pas encore de fin, est gardée aussi. Un agent qui n’a pas de shell ne peut la lancer : il peut renommer le nom ou terminer de nouveau son tour en laissant la remarque sans réponse.

Elle sort avec le code 1, la raison sur l’erreur standard, là où aucune remarque ne demeure sur le nom (`` no remark stands on `TransactionManager` ``), comme après un tour qui s’est terminé en laissant la remarque sans réponse ; quand la raison est vide ; et quand le journal ne peut être lu ou écrit.

### Combien de fois une remarque tombe juste

Une remarque est un sens à peser, non un ordre. Un programme voit le mot et non ce que l’on a voulu dire, de sorte que nombre de remarques sont sans objet : l’agent garde le nom et dit pourquoi.

## Les notices les plus proches d’un nouveau type

Un nouveau type se voit montrer aussi les notices qui ont le plus de mots en commun avec lui, chacune avec la première phrase de son but, qu’une remarque ait été faite ou non :

```text
`Voucher` is a new type; the concepts nearest to it: *Order* (src/order/): settle once what somebody buys and what they paid for it, so that nobody pays twice. Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

Une telle ligne ne répète pas un but que les remarques de la même modification, ou une ligne qui la précède, ont donné. Après la remarque sur `TransactionManager` ci-dessus, qui le cite, le concept est seulement nommé :

```text
`TransactionManager` is a new type; the concepts nearest to it: *Order* (src/order/). Say in your answer, in one line, whether it is one of them, a kind of one, a part of one, or none.
```

Les mots du type sont ceux de son nom et de ses champs, ou de ses variantes ; pour un `def` de Clojure, les clés du premier `[:map ...]` qu’il contient. Ceux d’une notice sont dans son nom, ses mots à employer et à éviter, son état et ses actions. Un mot que contiennent trois notices ou plus ne compte pour rien. Une notice est montrée quand elle a deux mots ou plus en commun avec le type, trois notices au plus, la plus proche en premier. Le concept dans le dossier duquel se trouve le fichier n’est pas montré. Une modification qui ajoute beaucoup de types reçoit cette ligne pour les trois premiers qui en ont une.

Deux remarques peuvent donner chacune le même but : seule une ligne sur les notices les plus proches l’omet.

<!-- translates d678464b0eba9260be2c1a8aa1e71646f6b75e44 -->
