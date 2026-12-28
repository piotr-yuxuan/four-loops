# Acceptation

Une acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup> est le `yes` que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> tape dans un terminal, au vu du texte d’un concept<sup>[📚](../lexicon.md#concept "concept")</sup> : [sa notice](entry.md) et [ses assertions](claims.md). four-loops conserve ce qu’il a accepté ; tout changement survenu depuis attend le propriétaire, sans faire échouer le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/states-of-an-entry-dark.svg">
  <img alt="Quand seul CONCEPT.proposed.md est écrit, le concept n’est que proposé ; quand CONCEPT.md l’est, le concept n’a encore jamais été accepté. Un yes fait accepter l’un et l’autre. Ensuite, ou bien quelqu’un propose et le concept a une proposition, jusqu’à un yes, ou jusqu’à un no si les fichiers sont tels qu’ils furent acceptés ; ou bien on modifie un fichier sur place et le concept est changé depuis, jusqu’à un yes ; ou bien on retire la notice et le concept a disparu, ce que clôt un yes." src="../diagrams/states-of-an-entry-light.svg">
</picture>

- **Dans tout autre état qu’*accepté*, un concept attend le propriétaire** et [à chacun de ces états répond une ligne de `check`](#où-en-est-un-concept).
- **Chacun peut proposer ; seul le propriétaire accepte** ([pourquoi](../why/why-only-you-accept.md)).
- **`no` retire la proposition**<sup>[📚](../lexicon.md#proposition "proposal")</sup> et le concept reprend alors l’état de ses fichiers. D’un concept qui n’était que proposé, il ne reste rien.

## Les fichiers

| Fichier | Contient | Écrit par |
|---|---|---|
| `CONCEPT.md`, `CONCEPT.als` | la notice et ses assertions, dans leur état actuel | le propriétaire, ou `four-loops accept` d’après une proposition |
| `CONCEPT.proposed.md`, `CONCEPT.proposed.als` | une proposition : tout le nouveau texte du fichier voisin | n’importe qui |
| `.four-loops/accepted/<name>.toml` | ce que le propriétaire a accepté d’un concept | `four-loops accept` |

Un dossier qui contient un `CONCEPT.proposed.md`, mais pas de `CONCEPT.md`, propose un concept pour la première fois.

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

- **Son nom** est celui du concept : son titre en minuscules, où chaque suite de caractères autres que des lettres et des chiffres devient un seul trait d’union. *Shopping list* donne `shopping-list.toml`. Deux concepts dont les titres donnent le même fichier ont un même nom, ce qui est une erreur. Il y a un enregistrement par concept, afin que deux branches n’entrent en conflit que si l’une et l’autre ont accepté le même concept.
- **`words`** s’y trouve quand le propriétaire a ajouté quelques mots.
- **Une empreinte**<sup>[📚](../lexicon.md#empreinte "digest")</sup> est celle du contenu du fichier, où les fins de ligne `\r\n` comptent pour `\n`.
- **Le dossier n’est pas enregistré**, de sorte que l’on peut le déplacer sans rien demander au propriétaire.
- **Les enregistrements comptent même quand git les ignore**, tout comme les [questions](questions.md#le-fichier).
- **Un fichier dont le nom commence par `.`**, tel le verrou qu’un éditeur y laisse, n’est ni un enregistrement ni une question.
- **Un fichier sous un nom que four-loops ne donne pas**, telle la copie que laisse un programme de synchronisation de dossiers quand deux machines ont écrit un même enregistrement, est illisible.

## Le nom d’un concept

C’est le titre de son `CONCEPT.md`. Le titre d’une proposition ne compte qu’en l’absence de notice. Quand une proposition change le titre, un seul `yes` écrit l’enregistrement du nouveau nom et retire celui de l’ancien.

## Où en est un concept

`four-loops check` donne, sans échouer pour autant, une ligne pour chaque concept qui attend le propriétaire :

| Ligne | Quand |
|---|---|
| `awaiting the owner: acceptance: Order was never accepted` | aucun enregistrement ne porte son nom |
| `awaiting the owner: acceptance: Order is to be accepted again: its record does not read` | une erreur nomme aussi cet enregistrement et dit pourquoi |
| `awaiting the owner: acceptance: Order changed since 2026-12-22: src/order/CONCEPT.md` | un fichier ne correspond plus à son empreinte, est apparu ou a disparu |
| `awaiting the owner: acceptance: Order has a proposal: src/order/CONCEPT.proposed.md` | une proposition attend, quel que soit l’état des fichiers |
| `awaiting the owner: acceptance: Order is gone, accepted on 2026-12-22` | un enregistrement existe, mais aucune notice ni proposition ne porte son nom |

Quand une proposition attend, le contrôle lit la notice et les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> telles qu’elles sont proposées : le texte de la proposition ou, pour un fichier que rien ne propose de changer, son état actuel. Une notice illisible est une erreur ; elle n’attend le propriétaire qu’une fois corrigée.

Un enregistrement illisible, tel celui qui contient les marques d’une fusion, est une erreur, dont le message nomme la commande qui la corrige. Il ne vaut pas acceptation : `accept` montre de nouveau le texte entier et récrit l’enregistrement. Quand aucun concept ne porte le nom du fichier, comme il arrive d’une copie, cette commande le retire, une fois que le propriétaire a tapé `yes`. Cela ne met fin à aucune acceptation, puisque ce fichier n’en vaut pas une.

## accept

`four-loops accept [<concept>]`, réservée au propriétaire, dans un terminal, passe en revue tout ce qui l’attend, un concept après l’autre, en commençant par ceux qui ont disparu. Si l’on donne un nom, elle ne s’occupe que d’un concept, désigné par son titre ou par son dossier, dont la dernière partie suffit, quelle que soit la casse : `Order`, `order`, `src/order`. Un dossier passe avant un titre et un titre avant la dernière partie d’un dossier. Un nom que portent plusieurs concepts est refusé et la commande donne le dossier de chacun.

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

Quand rien n’attend ici le propriétaire, elle le dit et nomme chaque autre arbre de travail du dépôt où quelque chose l’attend, avec la commande à y lancer. S’il a nommé un concept, elle ne le dit que de celui-là, `Nothing of Pantry awaits you here.`, car un autre peut l’attendre.

### Ce qu’elle montre

Pour chaque concept, dans cet ordre :

1. Le concept, son dossier et le nombre de concepts à passer en revue.
2. Ce qu’il en est des assertions, telles qu’elles seraient acceptées : `With the proposal, its claims hold: no case was found against them. They quote 2 of its sentences.`, ou `As it stands, ...` quand rien n’est proposé. Le nombre est celui des phrases du texte qu’un `check` cite, en tout ou en partie, chacune comptée une fois : les autres n’ont pas été éprouvées. Quand des assertions sont mises en défaut, elle les nomme, avec ce que le contrôle constate : `its sentences may not all hold together (PaidOnce)`. Des assertions mises en défaut, ou qu’Alloy n’a pu vérifier, n’empêchent pas le propriétaire d’accepter.
3. La raison pour laquelle le concept attend le propriétaire. Tant qu’une [question](questions.md) à son sujet est ouverte, une ligne nomme la première, à laquelle il faut répondre d’abord : `A question about it is open, one-pantry: answer it first, since your answer may change this text.` Le propriétaire peut accepter malgré tout.
4. Ce qu’il accepte :

   | Pour | On lui montre |
   |---|---|
   | une proposition qui porte sur des fichiers restés tels qu’il les a acceptés en dernier lieu | les lignes qui changent : `-` devant une ligne supprimée, `+` devant une ligne ajoutée, chaque groupe sous le titre de sa section ou, dans les assertions, sous la dernière ligne sans retrait qui le précède |
   | la même, quand l’une de ces lignes est le titre d’une section ou une marque de bloc délimité ou, dans les assertions, contient une accolade ou une marque de commentaire, `/*` ou `*/` | les lignes qui changent, puis tout le texte du fichier, puisqu’une ligne inchangée peut prendre un autre sens quand change une ligne qui la précède ; mais non pour un fichier nouveau, tel que les premières assertions, dont toutes les lignes sont déjà là |
   | un concept qui a disparu | qu’il a disparu, sans plus |
   | un [enregistrement illisible](#où-en-est-un-concept) dont aucun concept ne porte le nom | la raison, puis `No concept bears its name, and it accepts nothing.` |
   | tout autre | tout le texte de chaque fichier |

   Au-dessus du texte de la notice, les assertions figurent sous un titre qui les dit destinées au solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> et dispense le propriétaire de les lire. Quand une proposition ne change que les assertions, le titre n’en dit rien.
5. De nouveau, juste au-dessus de la ligne qu’il tape, puisque le texte peut occuper plusieurs écrans : tout ce que dit la deuxième ligne, hormis que les assertions tiennent, puis `The lines above the text say more.` et la ligne sur la question ouverte.

### Ce que tape le propriétaire

Après chaque texte, la commande lit une ligne, dont le premier mot décide, quelle que soit la casse. Une espace ou l’un des signes `,` `.` `:` `;` `!` met fin à ce mot :

| Ligne | Effet |
|---|---|
| `yes`, suivi ou non de quelques mots | Accepte ce qui a été montré. Chaque proposition prend la place de son fichier et les empreintes sont enregistrées avec le jour et les mots. Pour un concept qui a disparu, met fin à son acceptation : `Ended: the acceptance of Run.` Pour un enregistrement illisible dont aucun concept ne porte le nom, retire ce fichier seul : `Removed: .four-loops/accepted/run-1.toml.` |
| `no`, suivi ou non d’une raison | Retire la proposition et répète la raison ; aucun fichier du projet ne la conserve, mais [le journal](journal.md) s’en charge. Quand aucune proposition n’attend, ne change aucun fichier et le texte attend toujours le propriétaire. |
| toute autre chose, y compris une ligne vide | Ne change rien et passe au concept suivant. `not yet`, `no-one asked` et `yes?` ne valent ni `yes` ni `no`. |
| la fin de l’entrée, Ctrl-D | Ne change rien et met fin à la revue. Ce qui a été accepté auparavant le demeure et la commande donne la ligne pour git. Tant qu’un autre concept attend après celui-ci, l’invite le dit. |

Une ligne répond au texte affiché au-dessus d’elle : ce qui a été tapé ou collé avant que l’invite ne paraisse est écarté.

Le propriétaire n’accepte que ce qui lui a été montré : quand un fichier du concept a changé pendant qu’il lisait, rien n’est accepté ni décliné<sup>[📚](../lexicon.md#décliner "decline")</sup> et il en est averti.

### Quand un concept n’est pas soumis au propriétaire

La commande affiche la raison à la place du texte dans les cas suivants :

- Sa notice est illisible ;
- Alloy [refuse ses assertions](claims.md#comment-sécrit-un-constat), par exemple parce que leur syntaxe est fautive, ou elles contiennent un retour chariot isolé ;
- Une proposition lui donne le nom d’un autre concept, ou d’un concept disparu tant que le propriétaire n’a pas mis fin à son acceptation. De deux propositions d’un même nom, la première que le propriétaire accepte le prend et l’autre est alors refusée.

`four-loops decline` n’en retire pas moins la proposition.

### Ce qui suit une acceptation

Quand la notice acceptée contient la phrase que le propriétaire a choisie dans [une réponse](questions.md), cette réponse est marquée comme suivie.

Après chaque acceptation, la commande récrit ce qui est tiré des notices, comme le fait [`four-loops page`](commands.md#page). Quand cela ne se peut, par exemple tant qu’une autre notice est illisible, elle le dit et l’acceptation demeure.

### La ligne pour git

`accept` se termine par la ligne qui conserve dans git ce qui a été accepté et ce qui a été écrit par la même occasion, quoi que contienne l’index. Tant que cela n’est pas validé, aucun autre arbre de travail n’en dispose.

- **Le message.** Pour plusieurs concepts, le titre du commit en donne le nombre et son corps les nomme. Un enregistrement retiré parce qu’il était illisible n’est pas un concept : le commit dit `Remove a record that does not read`, dans son titre quand il n’y a rien d’autre, sinon dans son corps.
- **La ligne emporte ce que nomme la page des mots.** Ce qui est récrit fait mention de chaque concept du projet et `check` échouerait partout où la page arriverait sans les notices qu’elle nomme. La ligne ajoute donc la notice et les assertions de chaque autre concept que le dernier commit ne contient pas encore, ou les propositions d’un concept seulement proposé. Rien n’est accepté pour autant : ce concept attend le propriétaire comme auparavant, mais désormais dans chaque arbre de travail. Le corps du commit le nomme, comme dans `Add what the page names too: Refund`. La ligne ne contient rien d’autre : ni une proposition qui change une notice, ni une notice qui a été validée puis modifiée.
- **La ligne omet ce que git ignore et ne suit pas**, que git refuserait. Une phrase au-dessus d’elle nomme alors ces fichiers, puisque aucun autre arbre de travail ni aucun clone ne les aura : `Git ignores .four-loops/accepted/invoice.toml, CLAUDE.local.md: no other worktree and no clone will have it.` Quand git ignore tout ce qui a été écrit, cette phrase paraît seule, sans la ligne.
- **Une erreur qui met fin à la revue** n’empêche pas la ligne de paraître.
- **Tant qu’une fusion, un rebasage ou un cherry-pick est en cours**, la ligne y ajoute tout cela et ne valide rien : le commit qui met fin à l’opération le conserve. Quand git n’en a aucun à faire, comme dans un rebasage arrêté à `break`, le propriétaire valide ce qui a été ajouté ; une phrase au-dessus de la ligne le dit.

### Les caractères échappés à l’affichage

Un caractère auquel un terminal obéirait, qui est invisible ou qui change l’ordre d’une ligne s’affiche sous la forme `\u{1b}`, ici et dans tout ce qu’affichent `check` et les refus : tout caractère de contrôle, hormis le saut de ligne et la tabulation ; les caractères invisibles, qu’Unicode recense sous `Default_Ignorable_Code_Point`, tels le trait d’union conditionnel, les sélecteurs de variante et les étiquettes ; les marques de direction, U+202A à U+202E et U+2066 à U+2069 ; les séparateurs U+2028 et U+2029 ; les marques d’annotation, U+FFF9 à U+FFFB.

Chaque ligne affichée est une ligne du texte, laquelle ne se termine qu’à `\n`. Un retour chariot placé juste avant est celui de Windows et ne change rien : pour une proposition qui ne diffère que par là, la commande affiche `(no line changes)`. Partout ailleurs, il reste dans sa ligne, sous la forme `\u{d}`. Or Alloy y termine aussi la ligne et obéirait à ce que le propriétaire prend pour la suite d’un commentaire : les assertions qui contiennent ce retour chariot [sont refusées](claims.md#le-fichier).

## decline

`four-loops decline <concept>`, réservée au propriétaire, dans un terminal, retire aussitôt la proposition d’un concept et affiche la ligne qui conserve ce retrait dans git, quand git suivait la proposition. Quand le concept n’était que proposé, [la page](page.md#la-ligne-dun-concept-qui-nest-que-proposé) perd sa ligne, comme après un `no` : ce qui est tiré des notices est alors récrit, comme après une acceptation. Quand aucune proposition n’attend, `decline` ne change rien et dit où en est le concept.

## Codes de sortie

| Code | Quand |
|---|---|
| 0 | Quoi que tape le propriétaire, et quand rien ne l’attend. |
| 1 | L’entrée standard n’est pas un terminal : rien n’est montré et rien ne change. Ou bien un concept n’a pu être soumis au propriétaire, ou a changé pendant qu’il le lisait. |
| 2 | Le projet n’a aucun concept de ce nom ou dans ce dossier, ou en a plusieurs, ou il n’y a pas de projet. |

<!-- translates 6df8d952e102e6df1fd25451ae2a04bfa48c7229 -->
