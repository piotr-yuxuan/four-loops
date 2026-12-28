# Acceptation

Une acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> est le `yes` que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> tape dans un terminal devant le texte d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> qui lui est montré : [sa notice](entry.md) et [ses assertions](claims.md). four-loops garde ce qu’il a accepté ; tout changement survenu depuis l’attend, sans faire échouer le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-an-entry-dark.svg">
  <img alt="Où CONCEPT.proposed.md seul est écrit, un concept est seulement proposé ; où CONCEPT.md est écrit, il n’est jamais accepté encore. Un yes rend l’un et l’autre acceptés. Ensuite, quelqu’un propose et le concept a une proposition, jusqu’à yes, ou no si les fichiers sont tels qu’acceptés ; ou bien un fichier est modifié sur place et le concept est changé depuis, jusqu’à yes ; ou bien la notice est retirée et le concept a disparu, ce que clôt un yes." src="../diagrams/states-of-an-entry-light.svg">
</picture>

- **Tout état, hormis *accepté*, attend le propriétaire** et [`check` a une ligne pour chacun](#où-en-est-un-concept).
- **Chacun peut proposer ; seul le propriétaire accepte** ([pourquoi](../why/why-only-you-accept.md)).
- **`no` retire la proposition**<sup>[📚](../lexicon.md#proposition "proposal")</sup> et le concept en est alors au point où en sont ses fichiers. D’un concept qui n’était que proposé, il ne reste rien.

## Les fichiers

| Fichier | Contient | Écrit par |
|---|---|---|
| `CONCEPT.md`, `CONCEPT.als` | la notice et ses assertions, en leur état présent | le propriétaire, ou `four-loops accept` d’après une proposition |
| `CONCEPT.proposed.md`, `CONCEPT.proposed.als` | une proposition : tout le nouveau texte du fichier voisin | n’importe qui |
| `.four-loops/accepted/<name>.toml` | ce que le propriétaire a accepté d’un concept | `four-loops accept` |

Un dossier qui contient un `CONCEPT.proposed.md` et pas de `CONCEPT.md` propose un concept pour la première fois.

Pour un fichier, une seule proposition attend à la fois. Quiconque propose ensuite part de celle-ci : un texte écrit d’après la seule notice<sup>[📚](../lexicon.md#notice "entry")</sup> prendrait sa place et le propriétaire ne verrait jamais ce qu’elle demandait.

### Un enregistrement

```toml
# What the owner accepted, written by `four-loops accept` at a terminal. An edit here accepts nothing.
concept = "Order"
on = 2026-12-22
words = "Milk added to a paid order is a new order."

[files]
"CONCEPT.als" = "sha256:..."
"CONCEPT.md" = "sha256:..."
```

- **Son nom** est celui du concept : son titre en minuscules, où chaque suite de caractères autres que des lettres et des chiffres devient un seul trait d’union. *Shopping list* donne `shopping-list.toml`. Deux concepts dont les titres donnent le même fichier ont un même nom, ce qui est une erreur. Il y a un enregistrement par concept, afin que deux branches n’entrent en conflit que là où l’une et l’autre ont accepté le même.
- **`words`** s’y trouve quand le propriétaire a donné des mots.
- **Une empreinte**<sup>[📚](../lexicon.md#empreinte "digest")</sup> est celle du contenu du fichier, où les fins de ligne `\r\n` comptent pour `\n`.
- **Le dossier n’est pas enregistré**, de sorte que le déplacer ne demande rien au propriétaire.
- **Les enregistrements comptent même là où git les ignore**, comme les [questions](questions.md#le-fichier).
- **Un fichier dont le nom commence par `.`**, tel le verrou qu’un éditeur y laisse, n’est ni un enregistrement ni une question.
- **Un fichier sous un nom que four-loops ne donne pas**, telle la copie que laisse un programme de synchronisation de dossiers quand deux machines ont écrit un même enregistrement, est illisible.

## Le nom d’un concept

C’est le titre de son `CONCEPT.md`. Le titre d’une proposition ne compte que là où il n’y a pas de notice. Quand une proposition change le titre, un seul `yes` écrit l’enregistrement du nouveau nom et retire celui de l’ancien.

## Où en est un concept

`four-loops check` donne, sans échouer pour autant, une ligne pour chaque concept qui attend le propriétaire :

| Ligne | Quand |
|---|---|
| `awaiting the owner: acceptance: Order was never accepted` | aucun enregistrement ne porte son nom |
| `awaiting the owner: acceptance: Order is to be accepted again: its record does not read` | une erreur nomme aussi cet enregistrement et dit pourquoi |
| `awaiting the owner: acceptance: Order changed since 2026-12-22: src/order/CONCEPT.md` | un fichier diffère de son empreinte, est apparu ou a disparu |
| `awaiting the owner: acceptance: Order has a proposal: src/order/CONCEPT.proposed.md` | une proposition attend, quel que soit l’état des fichiers |
| `awaiting the owner: acceptance: Order is gone, accepted on 2026-12-22` | un enregistrement est là et aucune notice ni proposition ne porte son nom |

Là où une proposition attend, le contrôle lit la notice et les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> telles qu’elles sont proposées : le texte de la proposition, et le fichier en son état présent là où rien n’est proposé pour lui. Une notice illisible est une erreur ; elle n’attend personne tant qu’elle n’est pas corrigée.

Un enregistrement illisible, tel celui qui contient les marques d’une fusion, est une erreur qui nomme la commande propre à la corriger. Il n’accepte rien : `accept` montre de nouveau le texte entier et écrit l’enregistrement à neuf. Là où aucun concept ne porte le nom du fichier, comme pour une copie, cette commande le retire, une fois que le propriétaire a dit `yes`. Cela ne met fin à aucune acceptation, puisqu’un tel fichier n’accepte rien.

## accept

`four-loops accept [<concept>]`, réservée au propriétaire, dans un terminal, parcourt tout ce qui l’attend, un concept après l’autre, en commençant par ceux qui ont disparu. Avec un nom, elle ne parcourt qu’un concept, désigné par son titre ou par son dossier, dont la dernière partie suffit, quelle que soit la casse : `Order`, `order`, `src/order`. Un dossier passe avant un titre et un titre avant la dernière partie d’un dossier. Un nom que portent plusieurs concepts est refusé, avec le dossier de chacun.

```console
$ four-loops accept

Order, in src/order/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Words to use
- - status
  ## Words to avoid
+ - status: say payment

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
> yes, a status is what the van has
Accepted: Order.

This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/order.toml' 'AGENTS.md' 'src/order/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Order' -- '.four-loops/accepted/order.toml' 'AGENTS.md' 'src/order/CONCEPT.md' 'src/order/CONCEPT.proposed.md'
```

Quand rien n’attend ici le propriétaire, elle le dit et nomme chaque autre arbre de travail du dépôt où quelque chose l’attend, avec la commande à y lancer. Là où il a nommé un concept, elle ne le dit que de celui-là, `Nothing of Pantry awaits you here.`, car un autre peut l’attendre.

### Ce qu’elle montre

Pour chaque concept, dans cet ordre :

1. Le concept, son dossier et combien il y en a.
2. Si les assertions tiennent, telles qu’elles seraient acceptées : `With the proposal, its claims hold: no case was found against them. They quote 2 of its sentences.`, ou `As it stands, ...` là où rien n’est proposé. Le nombre est celui des phrases du texte qu’un `check` cite, en tout ou en partie, chacune comptée une fois : les autres n’ont pas été éprouvées. Là où des assertions sont mises en défaut, elle les nomme, avec ce que le contrôle constate : `its sentences may not all hold together (PaidOnce)`. Des assertions mises en défaut, ou qu’aucun Alloy n’a pu contrôler, n’empêchent pas le propriétaire d’accepter.
3. Pourquoi le concept l’attend. Tant qu’une [question](questions.md) à son sujet est ouverte, une ligne nomme la première, à laquelle il faut répondre d’abord : `A question about it is open, one-pantry: answer it first, since your answer may change this text.` Le propriétaire peut accepter malgré tout.
4. Ce qu’il accepte :

   | De | Il lui est montré |
   |---|---|
   | une proposition sur des fichiers restés tels qu’ils ont été acceptés en dernier | les lignes qui changent : `-` devant une ligne qui s’en va, `+` devant une ligne qui vient, chaque groupe sous le titre de sa section ou, dans les assertions, sous la dernière ligne au-dessus de lui qui ne soit pas en retrait |
   | la même, quand l’une de ces lignes est le titre d’une section ou une marque de bloc délimité ou, dans les assertions, contient une accolade ou une marque de commentaire, `/*` ou `*/` | les lignes qui changent, puis tout le texte du fichier, puisqu’une ligne qui reste peut en venir à dire autre chose quand une ligne au-dessus d’elle change ; non pour un fichier nouveau, tel que les premières assertions, dont toutes les lignes sont déjà là |
   | un concept qui a disparu | cela seulement |
   | un [enregistrement illisible](#où-en-est-un-concept) dont aucun concept ne porte le nom | la raison, puis `No concept bears its name, and it accepts nothing.` |
   | tout autre | tout le texte de chaque fichier |

   Au-dessus du texte de la notice, les assertions figurent sous un titre qui dit qu’elles sont pour le solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> et que le propriétaire n’a pas besoin de les lire. Là où une proposition ne change que les assertions, le titre ne le dit pas.
5. Une fois encore, juste au-dessus de la ligne qu’il tape, puisque le texte peut remplir plusieurs écrans : tout ce que dit la deuxième ligne, sauf que ses assertions tiennent, puis `The lines above the text say more.` et la ligne sur la question qui est ouverte.

### Ce que tape le propriétaire

Après chaque texte, la commande prend une ligne, dont le premier mot décide, quelle que soit la casse. Une espace ou l’un des signes `,` `.` `:` `;` `!` met fin à ce mot :

| Ligne | Effet |
|---|---|
| `yes`, suivi de mots ou non | Accepte ce qui a été montré. Chaque proposition prend la place de son fichier et les empreintes sont enregistrées avec le jour et les mots. Pour un concept qui a disparu, met fin à son acceptation : `Ended: the acceptance of Run.` Pour un enregistrement illisible dont aucun concept ne porte le nom, retire ce fichier seul : `Removed: .four-loops/accepted/run-1.toml.` |
| `no`, avec une raison ou non | Retire la proposition et affiche la raison en retour ; aucun fichier du projet ne la garde, mais [le journal](journal.md) la garde. Là où aucune proposition n’attend, ne change aucun fichier et le texte attend toujours le propriétaire. |
| toute autre chose, y compris une ligne vide | Ne change rien et passe au concept suivant. `not yet`, `no-one asked` et `yes?` ne sont ni `yes` ni `no`. |
| la fin de l’entrée, Ctrl-D | Ne change rien et met fin au parcours. Ce qui a été accepté auparavant est gardé et la ligne pour git est donnée. Tant qu’un autre concept attend après celui-ci, l’invite le dit. |

Une ligne répond au texte montré au-dessus d’elle : ce qui a été tapé ou collé avant que l’invite ne paraisse est jeté.

Ce qui est accepté est ce qui a été montré au propriétaire : quand un fichier du concept a changé pendant sa lecture, rien n’est accepté ni décliné<sup>[📚](../lexicon.md#décliner "decline")</sup> et il en est averti.

### Quand un concept n’est pas soumis au propriétaire

La raison est affichée à la place du texte dans l’un de ces cas :

- Sa notice est illisible ;
- Alloy [refuse ses assertions](claims.md#comment-sécrit-un-constat), telles celles dont la syntaxe est fautive, ou elles contiennent un retour chariot isolé ;
- Une proposition lui donne le nom d’un autre concept, ou d’un concept disparu tant que le propriétaire n’a pas mis fin à son acceptation. De deux propositions d’un même nom, la première que le propriétaire accepte le prend et l’autre est alors refusée.

`four-loops decline` n’en retire pas moins une telle proposition.

### Ce qui suit une acceptation

Quand la notice acceptée contient la phrase que le propriétaire a choisie dans [une réponse](questions.md), cette réponse est marquée comme suivie.

Après chaque acceptation, ce qui est tiré des notices est récrit, comme le fait [`four-loops page`](commands.md#page). Quand cela ne se peut, par exemple tant qu’une autre notice est illisible, la commande le dit et l’acceptation demeure.

### La ligne pour git

`accept` se termine par la ligne qui garde dans git ce qui a été accepté et ce qui a été écrit avec, quoi que contienne l’index. Tant que cela n’est pas validé, aucun autre arbre de travail ne l’a.

- **Le message.** Pour plusieurs concepts, le titre du commit les compte et son corps les nomme. Un enregistrement retiré parce qu’il était illisible n’est pas un concept : le commit dit `Remove a record that does not read`, dans son titre quand c’est là tout, sinon dans son corps.
- **La ligne emporte ce que nomme la page des mots.** Ce qui est récrit parle de chaque concept du projet et `check` échouerait partout où la page arriverait sans les notices qu’elle nomme. La ligne ajoute donc alors la notice et les assertions de chaque autre concept que le dernier commit ne contient pas encore, ou les propositions d’un concept seulement proposé. Cela n’accepte rien : un tel concept attend le propriétaire comme auparavant, désormais dans chaque arbre de travail. Le corps du commit le nomme, comme dans `Add what the page names too: Refund`. La ligne ne contient rien d’autre : ni une proposition qui change une notice, ni une notice qui a été validée puis modifiée.
- **La ligne omet ce que git ignore et ne suit pas**, que git refuserait. Une phrase au-dessus d’elle nomme alors ces fichiers, puisque aucun autre arbre de travail ni aucun clone ne les aura : `Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no clone will have it.` Là où git ignore tout ce qui a été écrit, il y a cette phrase et point de ligne.
- **Une erreur qui met fin au parcours** ne retient pas la ligne.
- **Tant qu’une fusion, un rebasage ou un cherry-pick est en cours**, la ligne y ajoute tout cela et ne valide rien : le commit qui y met fin le garde. Là où git n’en a aucun à faire, comme dans un rebasage arrêté à `break`, le propriétaire valide ce qui a été ajouté ; une phrase au-dessus de la ligne le dit.

### Ce qui est montré échappé

Un caractère auquel un terminal obéirait, qui ne montre rien ou qui réordonne une ligne est montré sous la forme `\u{1b}`, ici et dans tout ce qu’affichent `check` et les refus : tout caractère de contrôle, hormis le saut de ligne et la tabulation ; ceux qui ne montrent rien, qu’Unicode recense sous `Default_Ignorable_Code_Point`, tels le trait d’union conditionnel, les sélecteurs de variante et les étiquettes ; les marques de direction, U+202A à U+202E et U+2066 à U+2069 ; les séparateurs U+2028 et U+2029 ; les marques d’annotation, U+FFF9 à U+FFFB.

Une ligne montrée est une ligne du texte, laquelle ne finit qu’à `\n`. Un retour chariot placé juste devant est celui de Windows et ne change rien : une proposition qui ne diffère que par ceux-là montre `(no line changes)`. Partout ailleurs il reste dans sa ligne, sous la forme `\u{d}`. Alloy y termine aussi une ligne et obéirait à ce que le propriétaire prend pour la suite d’un commentaire : des assertions qui contiennent un tel retour chariot [sont refusées](claims.md#le-fichier).

## decline

`four-loops decline <concept>`, réservée au propriétaire, dans un terminal, retire aussitôt la proposition d’un concept et affiche la ligne qui garde ce retrait dans git, quand git suivait la proposition. Quand le concept n’était que proposé, [la page](page.md#la-ligne-dun-concept-qui-nest-que-proposé) perd sa ligne, comme après un `no` : ce qui est tiré des notices est alors récrit, comme après une acceptation. Là où aucune proposition n’attend, elle ne change rien et dit où en est le concept.

## Codes de sortie

| Code | Quand |
|---|---|
| 0 | Quoi que tape le propriétaire, et quand rien ne l’attend. |
| 1 | L’entrée standard n’est pas un terminal : rien n’est montré et rien ne change. Ou bien un concept n’a pu être soumis au propriétaire, ou a changé pendant sa lecture. |
| 2 | Le projet n’a aucun concept de ce nom ou dans ce dossier, ou en a plusieurs, ou il n’y a pas de projet. |

<!-- translates 6df8d952e102e6df1fd25451ae2a04bfa48c7229 -->
