# Comment les parties œuvrent ensemble

**four-loops tient en huit concepts<sup>[📚](../lexicon.md#concept "concept")</sup> et tout part des textes que vous avez acceptés<sup>[📚](../lexicon.md#accepter "accept")</sup>.** D’eux vient ce que rencontre un agent quand il écrit du code. Vers eux mène ce qui arrive quand un sens change. Vous y parlez deux fois en tout : une fois pour choisir, une fois pour accepter.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/eight-parts-dark.svg">
  <img alt="Concept contient les notices que vous avez acceptées. D’elles vient ce que rencontre un agent quand il écrit : Page, Conseil et Cloison. Quand un sens change, Assertion trouve un cas, Question vous le soumet et Acceptation recueille votre oui, qui change les notices. Journal garde une ligne de ce qui s’est passé." src="../diagrams/eight-parts-light.svg">
</picture>

Le huitième, **Journal**<sup>[📚](../lexicon.md#journal "journal")</sup>, garde une ligne de chaque remarque<sup>[📚](../lexicon.md#remarque "remark")</sup>, question<sup>[📚](../lexicon.md#question "question")</sup>, assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> mise en défaut, cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> franchie et acceptation, avec ce qu’il en est advenu, pour que vous jugiez d’après les faits si l’outil est utile.

## Les huit, chacun par son but

| Concept | But | Ce que vous en voyez |
|---|---|---|
| **Concept** | énoncer, dans vos mots, à quoi sert chaque idée d’un projet | la *notice*, `CONCEPT.md`, telle que `src/groceries/basket/CONCEPT.md` |
| **Page** (la page des mots) | donner à chaque agent les mots du projet avant qu’il n’écrive | une ligne pour chaque concept dans `AGENTS.md`, puis la notice entière quand un agent ouvre un fichier de son dossier avec les propres outils de Claude Code |
| **Wall** (la cloison) | donner à chaque concept un seul endroit dans le code | une erreur qui nomme une importation du dossier d’un concept dans celui d’un autre et l’endroit où ce code doit être |
| **Claim** (l’assertion) | trouver où une définition se contredit elle-même | des phrases d’une notice énoncées en Alloy, dans `CONCEPT.als`, et le cas qui en met une en défaut |
| **Question** | vous soumettre une décision sous la forme où vous décidez le mieux | un petit cas à deux issues ; la recommandation, après votre réponse |
| **Acceptance** (l’acceptation) | faire que le sens demeure le vôtre | tout ce qui diffère du texte que vous avez accepté, montré comme en attente de vous |
| **Advice** (le conseil) | dire à un agent ce qu’un mot veut dire ici, au moment où il l’emploie dans un nom | une remarque qui n’interdit rien et une seule question à la fin de son tour |
| **Journal** | vous faire savoir si l’outil est utile | `four-loops journal`, où votre marque dit ce qui était juste et ce qui était faux |

## Ce qui les lie

- **Chacun s’explique sans les autres.** *Claim* dit : cette phrase est mise en défaut et voici le cas. *Question* prend un cas et deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>, de qui que ce soit.
- **Aucun n’appelle l’autre.** Si *Claim* écrivait des questions, nul ne pourrait comprendre ni changer l’un sans l’autre.
- **Ce qui les joint s’écrit entre eux** : *quand une assertion est mise en défaut, une question est posée, avec le cas qui la met en défaut.* four-loops nomme cela une **synchronisation**<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>, d’après [Daniel Jackson](concept-design.md). Chacune est un fichier de `src/syncs/`, le seul dossier qui puisse importer tous les concepts.

Voici les synchronisations d’aujourd’hui :

| Quand | Alors | Où vous la rencontrez |
|---|---|---|
| Une notice est nouvelle ou changée | *Page* écrit sa ligne et le fichier de son dossier ; *Wall* tient compte de son dossier | `four-loops page` et un oui à `four-loops accept` |
| | *Acceptance* la montre comme en attente de vous | `four-loops check` |
| Vous êtes sur le point d’accepter | *Claim* dit si les assertions tiennent | `four-loops accept` |
| Une assertion est mise en défaut | *Question* prend le cas qui la met en défaut | `four-loops question ask`, que `check` dit à l’agent de lancer |
| Vous répondez | un agent écrit dans une proposition la phrase que vous avez choisie ; où l’issue n’en énonce aucune, il répare le code ou les assertions ; après `neither`, vos propres mots disent la suite | le dialogue de Claude, par la compétence `open-questions`, ou `four-loops question answer` |
| Un agent modifie une notice | la modification est refusée et l’on dit à l’agent de proposer | Claude Code, par les réglages du projet et par [le guichet](../reference/hook.md) (*hook*) |
| Un sous-agent commence sans les instructions du projet | *Page* lui donne la page | le même guichet |
| Un agent ajoute un nom qui contient un mot d’un concept | *Advice* lui dit ce que le mot veut dire ici | le même guichet |
| Un agent achève son tour et un tel nom subsiste | *Advice* lui demande, une seule fois, de corriger le nom ou de dire pourquoi il reste | le même guichet et `four-loops keep` |
| Un mot est demandé, une remarque est faite, une assertion est mise en défaut, une cloison est franchie, une question est posée, un texte est accepté ou décliné | *Journal* en garde une ligne | `four-loops journal` |

**Une synchronisation a lieu quand une commande s’exécute ou que le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> est appelé**, car rien ne reste en éveil pour surveiller vos fichiers. C’est pourquoi `four-loops check` se place avant chaque commit : il trouve tout ce qui n’est plus à jour, quel qu’en soit l’auteur.

## Une modification du code, suivie pas à pas

Vous demandez à un agent : *Que je puisse racheter les commissions de la semaine passée.* Le programme est celui d’[Une idée, un nom](one-idea-one-name.md).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-edit-dark.svg">
  <img alt="La page dit à l’agent, au début de sa session, que Basket, le panier, contient ce que vous êtes sur le point d’acheter. L’agent importe Order, la commande, dans basket ; le contrôle nomme l’importation qui franchit la cloison ; l’agent écrit une synchronisation et le contrôle passe." src="../diagrams/one-edit-light.svg">
</picture>

1. **L’agent lit d’abord vos mots.** La page a une ligne pour *Basket*, le panier, de sorte que l’agent sait que ce que l’on est sur le point d’acheter a ici un nom et un endroit :

   ```markdown
   - **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
   ```

2. **Il franchit une cloison.** Les articles de la semaine passée sont dans une commande : il fait donc venir ce type là où il travaille, `from groceries.order import Order`, et le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> nomme la ligne et trois moyens d’en sortir :

   ```console
   error: wall: src/groceries/basket/again.py:3: `groceries.order.Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   Avec cette seule importation, on ne pourrait plus lire, tester ni changer *Basket* sans *Order*, la commande.

3. **Il met la ligne à sa place.** *When an order is bought again, its items join the basket* (quand une commande est achetée de nouveau, ses articles rejoignent le panier) n’est une phrase ni de l’un ni de l’autre concept ; elle reçoit donc un fichier à elle :

   ```python
   # src/groceries/syncs/buying_again.py: when an order is bought again, its items join the basket.
   from groceries.basket import Basket
   from groceries.order import Order


   def buy_again(basket: Basket, last: Order) -> None:
       basket.put(last.items)
   ```

Vous n’avez rien fait et l’écran montre le lait, les œufs et le pain, qui sont ce que vous payez.

### Si l’agent avait tout de même écrit un `CartManager`

- **Rien n’aurait échoué.** Un nouveau type qui n’importe rien de *Basket* ne franchit aucune cloison et aucune notice<sup>[📚](../lexicon.md#notice "entry")</sup> n’a changé.
- **Dans Claude Code, l’agent en est averti à côté du résultat de sa modification :**

  ```text
  `CartManager` (src/groceries/order/again.py): *Basket* avoids *cart* and says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else (src/groceries/basket/). Keep the name only if it means something else here.
  ```

- **C’est lui qui juge, puisqu’un programme voit le mot et non ce qu’on voulait dire.** Si le nom subsiste à la fin de son tour, on lui demande une seule fois de le corriger ou de dire pourquoi il reste, comme par `four-loops keep CartManager 'The shop calls its service so.'`
- **Bien des remarques ne s’appliquent pas** et le nom reste alors.

## Un changement de sens, suivi pas à pas

Vous demandez : *Que je puisse ajouter du lait à une commande que j’ai payée.* La notice d’*Order* ne connaît rien de tel.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-change-of-meaning-dark.svg">
  <img alt="L’agent propose qu’une commande payée puisse prendre d’autres articles ; le contrôle trouve que la phrase « une commande ne se paie qu’une fois » est mise en défaut ; l’agent vous soumet une histoire à deux issues ; vous répondez ; l’agent écrit votre phrase dans la proposition et vous l’acceptez." src="../diagrams/one-change-of-meaning-light.svg">
</picture>

1. **L’agent propose et n’a pas le droit de modifier.** À côté de la notice, il écrit de nouveau le texte entier avec une action de plus, *add (order, item) : une commande payée prend aussi cet article et attend d’être payée de nouveau*, qu’il énonce aussi en Alloy. Tout autre agent continue avec le texte que vous avez accepté.

2. **Une phrase est mise en défaut.** La notice dit déjà *An order is paid once* (une commande ne se paie qu’une fois) ; le solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> trouve une commande qui fut payée et n’a plus aucun paiement :

   ```console
   ...
   error: claim: src/groceries/order/CONCEPT.proposed.als:28: PaidOnce breaks: "An order is paid once."
     pre = State$2, post = State$3, o = Order$3
     State$2: placed Order$3; payment ..., Order$3 -> Voucher$0
     State$3: placed Order$3; payment ...
     ...
     four-loops question ask <id> --claim order.PaidOnce
   ```

   L’agent aurait pu sans peine faire disparaître l’erreur, en ôtant la phrase. Ce qu’*est* une commande est devenu indécis et c’est à vous de le dire.

3. **Vous recevez le cas, conté comme une chose qui pourrait vous arriver.** Vous payez des œufs le lundi, puis, le mardi, du lait ajouté à cette commande ; le mercredi, la liste montre soit (1) une seule commande, payée le mardi, sans rien qui rappelle le paiement du lundi, soit (2) deux commandes, payées chacune en son jour :

   ```text
   You order eggs on Monday evening, and pay 220p. On Tuesday morning you ask for milk to be added to that order,
   and pay for it. On Wednesday you look up what you paid.

   1. The list shows one order, eggs and milk, paid on Tuesday. Nothing says any more that you paid on Monday.
      The entry would then say: "An order that is paid may take more items, and is then paid again."

   2. The list shows two orders: eggs, paid on Monday, and milk, paid on Tuesday.
      The entry would then say: "An order that is paid takes no more items: what comes later is a new order."
   ```

4. **Vous répondez `2` et lisez alors seulement ce que l’agent aurait recommandé.** Tant qu’une question est ouverte, `check` dit qu’elle vous attend et n’échoue pas.

5. **Vous acceptez le texte.** `four-loops accept` dit que les assertions tiennent, puis montre la ligne qui change :

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An order that is paid takes no more items: what comes later is a new order.
   ...
   > yes
   Accepted: Order.
   ```

6. **Le reste découle de votre oui.** La proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> prend la place de la notice, la page est écrite de nouveau et l’outil affiche pour finir la ligne de `git` qui garde le tout, qu’il vous revient de lancer. Le code vient en dernier : quelques lignes dans la synchronisation que vous avez vue.

Vous avez tapé deux lignes en tout, l’une pour choisir, l’autre pour accepter. [Pourquoi vous seul acceptez un sens](why-only-you-accept.md) dit pourquoi ni l’une ni l’autre ne fut laissée à un agent et [Ce que vaut une assertion](what-a-claim-is-worth.md) jusqu’où vous pouvez vous fier à ce qu’a dit le solveur.

<!-- translates b46e248397419883c488144efdc489792b8a9ec6 -->
