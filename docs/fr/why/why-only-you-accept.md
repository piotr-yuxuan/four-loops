# Pourquoi vous seul acceptez un sens

**Un agent peut écrire le code, les tests, le brouillon d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> et une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> pour en changer une. Il n’a pas le droit de dire *oui, c’est ce que nous voulons dire*.** Cela vous est réservé, dans un terminal, parce qu’un sens changé est le seul défaut qui ne laisse aucune trace dans un projet : chaque fichier s’accorde avec tous les autres et vous seul vous trompez sur votre propre programme.

## Un changement que nul ne remarquerait

La notice d’*Order*, la commande, porte la phrase *une commande ne se paie qu’une fois*. Vous demandez à un agent que l’on puisse ajouter du lait à une commande déjà payée ; le code le plus simple rouvre la commande payée. Supposez que l’agent ait le droit de modifier la notice :

1. Il change la phrase en *une commande peut se payer plus d’une fois*, afin que le texte et le code s’accordent.
2. Il change l’assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> qui énonce la phrase, afin que le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> passe.
3. Il réunit les trois en un seul commit, au message limpide.

Cherchez maintenant le défaut. Le code fait ce que vous avez demandé, la notice décrit le code et les assertions tiennent. Aucun outil n’y peut rien trouver à redire.

**Un seul désaccord subsiste : il est dans votre tête.** Vous croyez encore qu’une commande ne se paie qu’une fois. La prochaine fois que vous lirez « payée mardi », vous tiendrez pour acquis que rien ne fut payé lundi et vous donnerez votre instruction suivante d’après une idée que le programme n’a plus.

La notice est donc plus que de la documentation. Elle est l’endroit où l’on sait que le programme et l’idée que vous en avez s’accordent, parce que la dernière chose qui soit arrivée à ce texte, c’est que vous l’avez lu et avez dit oui.

## D’une proposition à votre oui

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-yes-dark.svg">
  <img alt="Un texte proposé devient le texte accepté quand vous tapez yes et disparaît quand vous tapez no. Un texte accepté que quelqu’un modifie sans vous se montre comme changé, jusqu’à ce que vous le lisiez et tapiez yes." src="../diagrams/your-yes-light.svg">
</picture>

Tant qu’une proposition attend, tout agent continue avec le texte que vous avez accepté<sup>[📚](../lexicon.md#accepter "accept")</sup>.

## Un oui doit vouloir dire quelque chose

Un oui donné sans comprendre est pire que l’absence de oui, puisque chacun s’y fiera. Or ceux qui n’entendent pas tout à fait un énoncé général penchent à y consentir : quand on demanda à soixante-deux personnes si un texte formel gardait un robot hors de danger, 45 % des réponses furent justes et les erreurs penchaient vers le oui ([Siu et autres](https://arxiv.org/abs/2305.17258)). Quatre habitudes de l’outil viennent de là :

- **On vous interroge par un cas, non par une règle.** Non pas « une commande payée peut-elle être rouverte ? », mais les œufs du lundi, le lait que vous ajoutez le mardi et les deux listes que vous pourriez voir le mercredi. Dans une expérience, pour les tâches où les deux manières de demander différaient le plus, ceux qui jugeaient des cas eurent raison environ 70 % du temps et ceux qui choisissaient entre des textes, de 22 à 40 % ([Prasad et autres](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2026.22), les auteurs de l’outil qui fut essayé).

- **Vous pouvez écarter les deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>.** `neither` (ni l’une ni l’autre) est une réponse, `not yet` (pas encore) en est une aussi.

- **La recommandation vient après votre réponse.** Une suggestion que l’on montre d’abord tend à être suivie, bonne ou mauvaise. Les personnes qui durent se faire d’abord leur propre avis, demander la suggestion ou l’attendre acceptèrent 48 % des mauvaises, contre 64 % ([Buçinca et autres](https://arxiv.org/abs/2102.09692)). Le fichier de la question la contient en clair, puisque rien dans votre propre dépôt ne vous est caché : répondez d’abord, lisez le fichier ensuite.

- **On vous montre exactement ce que vous acceptez** et ce que l’on vous a montré est ce qui est enregistré.

Une réponse n’est pas encore une acceptation. Elle choisit entre deux issues ; un agent écrit ensuite la phrase et pourrait l’écrire mal. Le second pas vous montre le texte même.

**Avant de taper `yes`, vous devez avoir compris les phrases de la notice ; rien d’autre à l’écran ne l’exige.** Les assertions sont montrées aussi, en Alloy, pour qu’un programme s’efforce de les mettre en défaut : vous n’avez pas à les lire. Si une phrase de la notice vous échappe, ne tapez rien et demandez à l’agent un cas plus petit.

## Pourquoi attendre n’est pas échouer

**Ce qui vous attend ne fait jamais échouer `four-loops check`.** S’il en était autrement, une phrase proposée à deux heures du matin arrêterait tout travail jusqu’à votre réveil et vous taperiez `yes` pour le remettre en marche, ce qui est la pire raison d’un oui.

- Le contrôle dit à chaque passage que quelque chose attend et sa dernière ligne donne la commande qui y répond.
- **Inconvénient :** le travail qui a besoin du nouveau sens attend, ou se fait sur une supposition que vous écarterez peut-être.
- **Inconvénient :** rien, hormis votre attention, n’abrège la liste. Une liste qui s’allonge de semaine en semaine dit que les notices contiennent trop ou que l’on vous interroge trop tôt.

Ce qui n’exige de vous aucune décision fait bel et bien échouer le contrôle : une notice illisible, une page qui n’est plus à jour, une importation qui franchit une cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> et une assertion mise en défaut, tant que nul ne vous a interrogé à son sujet.

## Ce qui arrête un agent et ce qui ne l’arrête pas

Il en est ainsi une fois que `four-loops init` a préparé le projet. Avec [les mots seuls](../how-to/take-the-words-alone.md#savoir-ce-qui-manque), rien ne refuse une modification et la dernière ligne vaut pour toutes les tentatives.

| Un agent tente de | Ce qui arrive |
|---|---|
| modifier une notice ou ses assertions avec les propres outils de Claude Code | Refusé par les règles d’interdiction du `.claude/settings.json` du projet, même où four-loops n’est pas installé. Elles couvrent les dossiers placés immédiatement sous celui des concepts ; une notice plus profonde, telle que `src/groceries/basket/CONCEPT.md` où les concepts sont dans `src/`, n’est gardée que par [le guichet](../reference/hook.md#à-côté-des-règles-dinterdiction) (*hook*). |
| en écrire une depuis le shell, par `sed -i`, `>`, `mv` ou `git restore` | Refusé par [le guichet](../reference/hook.md), qui lit la commande et dit à l’agent de proposer. |
| lancer `four-loops accept` ou `four-loops decline` | Refusé par le guichet et par la commande elle-même, qui veut un terminal et n’en trouve aucun. |
| écrire la notice par un script de son cru, ou dans une session qui n’a pas été ouverte à la racine du projet, ou en étant un autre agent que Claude Code | **Non arrêté.** La notice est changée. |

- **Un changement qui n’a pas été arrêté est trouvé.** `.four-loops/accepted/` garde une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> du texte auquel vous avez dit oui, que `check` compare chaque fois :

  ```console
  awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
  ```

- **Il est trouvé, non défait.** Tant que vous n’avez pas regardé, des agents peuvent lire le texte changé. `git diff` montre le changement.

- **Un agent résolu à tromper pourrait contrefaire votre oui.** Il peut faire sur votre machine tout ce que vous y pouvez faire, ainsi lancer `accept` dans un programme qui imite un terminal. Reste git : une acceptation est un changement apporté à un fichier, dans un commit, signé si vous signez les vôtres. Celle dont vous n’avez pas souvenir n’était pas de vous.

La protection est faite contre la dérive<sup>[📚](../lexicon.md#dérive "drift")</sup>, non contre la malveillance. On demande quelque chose à des agents, ils trouvent une phrase en travers du chemin et ils sont obligeants. Contre cela, un refus qui dit ce qu’il faut faire à la place suffit presque toujours.

## Ce qui échappe à cette protection

- **Votre propre hâte.** Vous pouvez taper `yes` neuf fois sans lire : neuf acceptations sont enregistrées.
- **Le code.** Vous acceptez ce qu’un mot veut dire, non que le programme s’y tienne. Pour cela, vous avez les tests, les relectures et les cloisons.
- **Ce que nul n’a proposé.** Si une idée est entrée dans le code sans aucune notice, rien ne vous attend.

Les commandes sont dans la référence : [acceptation](../reference/acceptance.md) et [questions](../reference/questions.md).

<!-- translates ac597a0c4c71bc1e23434b37c607ef63c87ec4d6 -->
