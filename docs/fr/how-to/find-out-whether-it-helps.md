# Savoir si l’outil est utile

Au terme de ce guide, vous saurez, d’après ce qui est arrivé dans votre projet, quelles parties de four-loops y sont utiles, lesquelles ne font qu’encombrer et ce qu’il faut changer. Il vous est utile après quelques semaines d’usage, quand vous n’avez encore qu’une impression. Pendant ce temps, four-loops a tenu un journal<sup>[📚](../lexicon.md#journal "journal")</sup>, dont vous jugerez quelques lignes. Pour ce que l’on a observé dans d’autres projets, lisez [Ce qu’il apporte](../why/what-it-brings.md).

L’exemple est `groceries`, un projet en Python qui a ses concepts<sup>[📚](../lexicon.md#concept "concept")</sup> depuis trois semaines.

## Lire le journal

Dans un terminal, n’importe où dans le dépôt, lancez la commande que voici :

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open
words: 21 asked
claims: 3 broken, 2 holding again; since they broke, 2 had the question answered, 2 the entry accepted
questions: 4 asked, 3 answered, 0 withdrawn, 1 open; 2 of 3 took the recommendation, 1 after seeing it
entries: 2 accepted, 1 declined
walls: 1 crossed, 1 mended
...
72  2026-12-21T16:40:12Z  remark given  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py
74  2026-12-21T16:45:31Z  remark kept  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py
```

- **À chacune des premières lignes correspond une partie de l’outil** : combien de fois cette partie a parlé, puis ce qu’il en est advenu ;
- **Au-dessous viennent les vingt derniers événements**, chacun avec son numéro. La ligne d’une remarque<sup>[📚](../lexicon.md#remarque "remark")</sup> donne le nom, puis, entre parenthèses, le mot qu’il contient et le concept qui se prononce sur ce mot. Le numéro 73 manque : il dit seulement que l’agent a été interrogé sur la remarque et la liste l’omet.

<details><summary>Le journal ne contient aucune remarque, ou beaucoup y restent ouvertes</summary>

Vous n’avez rien à mettre en marche : chaque commande, ainsi que le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) de Claude Code, ajoute une ligne quand il se passe quelque chose. Le journal se trouve dans le dossier de git lui-même, `.git/four-loops/journal.jsonl`, si bien qu’il n’entre jamais dans un commit et que vous seul en disposez.

Encore faut-il que Claude Code appelle le guichet à deux moments : dès qu’un agent a écrit un nom et à la fin de son tour. Dans un projet préparé par une version plus ancienne de four-loops, l’un des deux appels manque, ou les deux ; son journal ne contient alors aucune remarque, ou ne dit jamais ce que deviennent celles qu’il contient. Relancez `init`, avec le langage que vous aviez donné la première fois. Elle ajoute ce qui manque et ne change rien d’autre :

```console
$ four-loops init python
...
completed: .claude/settings.json
...
```

Ouvrez une nouvelle session de Claude Code, afin que le guichet entre en service.

</details>

## Poser une question à chaque partie

Une remarque est ce qu’on dit à un agent d’un mot contenu dans un nom qu’il vient d’écrire. La ligne `remarks:` compte ce qu’il est advenu de chacune et dit *open*, ouverte, celle qui n’a pas pris fin, comme il arrive tant que le tour se poursuit :

```mermaid
flowchart TD
  G["given, donnée : on dit à l’agent ce qu’un mot veut dire ici"] --> E{"À la fin de son tour, qu’est devenu le nom ?"}
  E -->|"il a disparu"| M["mended, réparée"]
  E -->|"il demeure et l’agent a dit pourquoi"| K["kept, nom gardé"]
  E -->|"il demeure, sans raison donnée"| A["On demande une fois à l’agent de renommer, ou de dire pourquoi le nom reste"]
  A -->|"il renomme"| M
  A -->|"il dit pourquoi"| K
  A -->|"il ne fait ni l’un ni l’autre"| U["unanswered, sans réponse"]
```

- **Remarques : l’agent a-t-il corrigé le nom ?** Ici, sept noms sur quinze ne se trouvent plus où la remarque les avait relevés. La plupart ont sans doute été changés à cause d’elle, mais le journal ne peut dire pourquoi un nom a disparu : le fichier a pu être déplacé, ou quelqu’un d’autre a pu retirer le nom. Les cinq qui furent gardés ne sont pas des échecs : l’agent a donné une raison et vous verrez [plus bas](#lire-pourquoi-des-noms-furent-gardés) si elle était bonne. Un nom que l’on récrit après en avoir donné la raison compte de nouveau parmi les noms gardés. De nombreuses remarques *unanswered*, sans réponse, montrent que les agents finissent leur tour sans écouter ;
- **Mots : les agents s’informent-ils avant de nommer quelque chose ?** La page des mots le leur demande. Si ce nombre reste à 0, ils n’en font rien ;
- **Assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> : quelque chose a-t-il changé après qu’Alloy a dit non ?** Une assertion mise en défaut a servi quand vous avez répondu à la question qu’elle soulève, ou accepté<sup>[📚](../lexicon.md#accepter "accept")</sup> un nouveau texte de sa notice<sup>[📚](../lexicon.md#notice "entry")</sup>. Celle que rien n’a suivie n’a fait que du bruit, ou attend encore ;
- **Questions : avez-vous choisi, ou seulement acquiescé ?** Si vous suivez chaque fois la recommandation et que, de plus en plus souvent, vous l’avez lue d’avance, c’est que vous ne décidez plus. Demandez que l’on vous pose moins de questions, sur ce qui vous importe davantage ;
- **Cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> : le franchissement a-t-il été corrigé ?** Celui qui paraît puis disparaît, c’est un agent à qui l’on a dit où placer son code.

Une partie dont tous les comptes sont à 0 vous a coûté quelque chose, ne fût-ce qu’une ligne de la page, et ne vous a encore rien rapporté.

## Marquer quelques événements

Prenez quelques remarques dans la liste, allez voir le nom dans son fichier et marquez chacune d’elles par son numéro. Les comptes disent ce qui a suivi une remarque. Vous seul savez si elle était juste, car un agent peut fort bien obéir à une remarque erronée :

```console
$ four-loops journal mark 72 wrong "The shop sends a cart, and we name it as it does."
72  2026-12-21T16:40:12Z  remark given  CartItemDTO (cart, Basket)  src/groceries/order/shop_api.py  wrong: The shop sends a cart, and we name it as it does.
```

`right` (juste) ou `wrong` (erronée) suffit ; les mots que vous ajoutez vous serviront à vous-même, dans quelques semaines. Vous êtes-vous trompé de marque ? Marquez de nouveau : c’est la dernière marque qui compte. Un agent ne peut le faire à votre place.

Dix marques en disent plus long que cent événements qui n’en portent aucune. Elles paraissent alors à la fin de la ligne de chaque partie :

```console
$ four-loops journal
since 2026-12-01: 74 events
remarks: 15 given, 7 mended, 5 kept, 2 unanswered, 1 open; you marked 10: 8 right, 2 wrong
...
```

## Lire pourquoi des noms furent gardés

Tirez la liste des raisons du fichier du journal, puisque `four-loops journal` n’en montre aucune et s’arrête après vingt événements. Chaque ligne du fichier est un événement et `said`, à la fin de la ligne, en est la raison :

```console
$ grep . "$(git rev-parse --git-common-dir)/four-loops/journal.jsonl" | grep -n '"remark kept"'
...
74:{"at":"2026-12-21T16:45:31Z","what":"remark kept",...,"name":"CartItemDTO","word":"cart","concept":"Basket","said":"The shop calls it so."}
```

Le nombre placé au début est le numéro de l’événement, dont vous vous servez pour le marquer. Avec `"remark given"` à la place de `"remark kept"`, la même commande énumère toutes les remarques, les plus anciennes comprises, chacune avec ce que l’on a dit à l’agent.

## En tirer parti

- **Un même mot vous vaut sans cesse des remarques erronées.** La notice évite un mot dont le projet a besoin. Demandez à un agent de proposer la notice [sans ce mot](change-what-a-concept-means.md), ou avec une note qui dise quand il convient ;
- **Les agents gardent sans cesse des noms pour la même raison**, comme le montre la commande ci-dessus. Cette raison a sa place dans la notice, où tout agent la lit ;
- **Une assertion est mise en défaut et rien ne suit.** Voyez ce qui attend, avec `four-loops check`, et [répondez à la question](answer-a-question.md) ;
- **Une partie n’est jamais utile.** Passez-vous-en : un concept peut se passer d’assertions et une notice peut n’éviter aucun mot.

## Voir aussi

- [Le journal](../reference/journal.md) : chaque sorte d’événement et ce que contient exactement chaque compte ;
- [Conseils sur les noms](../reference/advice.md#à-la-fin-dun-tour) : ce qu’on demande à un agent à la fin de son tour.

<!-- translates 4b2867fea7f7f2e96022405b1dfbbafda35e8e8e -->
