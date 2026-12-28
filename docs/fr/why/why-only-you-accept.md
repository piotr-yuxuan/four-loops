# Pourquoi vous seul acceptez un sens

**Un agent peut écrire le code, les tests, le brouillon d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> et une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> pour en changer une. Il n’a pas le droit de déclarer *oui, c’est bien là ce que nous voulons dire*.** Ce droit vous est réservé, dans un terminal, parce qu’un sens altéré est le seul défaut qui ne laisse aucune trace dans un projet : tous les fichiers s’accordent entre eux et vous êtes seul à vous tromper sur votre propre programme.

## Un changement que nul ne remarquerait

La notice d’*Order*, la commande, contient la phrase *une commande ne se paie qu’une fois*. Vous demandez à un agent que l’on puisse ajouter du lait à une commande déjà payée ; le code le plus simple consiste à rouvrir la commande payée. Supposez que l’agent ait le droit de modifier la notice :

1. Il change la phrase en *une commande peut se payer plus d’une fois*, afin que le texte et le code s’accordent.
2. Il change l’assertion<sup>[📚](../lexicon.md#assertion "claim")</sup> qui énonce la phrase, afin que le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup> réussisse.
3. Il réunit les trois en un seul commit, au message limpide.

Cherchez maintenant le défaut. Le code fait ce que vous avez demandé, la notice décrit le code et les assertions tiennent. Aucun outil n’y peut rien trouver à redire.

**Un seul désaccord subsiste : il est dans votre esprit.** Vous croyez encore qu’une commande ne se paie qu’une fois. Lorsque vous lirez ensuite « payée mardi », vous tiendrez pour acquis que rien ne fut payé lundi et votre prochaine instruction reposera sur une idée qui n’est plus celle du programme.

La notice est donc plus qu’une documentation. Elle est le lieu où s’accordent à coup sûr le programme et l’idée que vous vous en faites, car nul n’a touché à ce texte depuis que vous l’avez lu et y avez donné votre assentiment.

## D’une proposition à votre assentiment

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/your-yes-dark.svg">
  <img alt="Un texte proposé devient le texte accepté quand vous tapez yes et disparaît quand vous tapez no. Un texte accepté que quelqu’un modifie sans vous est signalé comme changé, jusqu’à ce que vous le lisiez et tapiez yes." src="../diagrams/your-yes-light.svg">
</picture>

Tant qu’une proposition attend, tous les agents s’en tiennent au texte que vous avez accepté<sup>[📚](../lexicon.md#accepter "accept")</sup>.

## Un assentiment doit avoir un sens

Mieux vaut se taire que d’acquiescer sans comprendre, puisque chacun se fiera à cet assentiment. Or ceux qui n’entendent pas tout à fait un énoncé général inclinent à y consentir : quand on demanda à soixante-deux personnes si un texte formel préservait un robot de tout danger, 45 % des réponses furent justes et les erreurs penchaient vers l’affirmative ([Siu et autres](https://arxiv.org/abs/2305.17258)). De là quatre habitudes de l’outil :

- **On vous interroge sur un cas, non sur une règle.** Non pas « une commande payée peut-elle être rouverte ? », mais les œufs du lundi, le lait que vous ajoutez le mardi et les deux listes que vous pourriez voir le mercredi. Dans une expérience, pour les tâches où les deux manières d’interroger différaient le plus, la part des réponses justes fut d’environ 70 % chez ceux qui jugeaient des cas et, chez ceux qui choisissaient entre des textes, de 22 à 40 % ([Prasad et autres](https://drops.dagstuhl.de/entities/document/10.4230/LIPIcs.ECOOP.2026.22), qui sont les auteurs de l’outil essayé).

- **Vous pouvez écarter les deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>.** `neither` (ni l’une ni l’autre) est une réponse, `not yet` (pas encore) en est une autre.

- **La recommandation vient après votre réponse.** On incline à suivre, bonne ou mauvaise, une suggestion que l’on a vue d’abord. Ceux qui durent au préalable se former un avis, demander la suggestion ou l’attendre acceptèrent 48 % des mauvaises, contre 64 % ([Buçinca et autres](https://arxiv.org/abs/2102.09692)). Le fichier de la question la donne en clair, puisque rien dans votre propre dépôt ne vous est caché : répondez d’abord, lisez le fichier ensuite.

- **On vous montre exactement ce que vous acceptez** et c’est cela même que l’on enregistre.

Une réponse n’est pas encore une acceptation. Elle choisit entre deux issues ; un agent rédige ensuite la phrase et pourrait la rédiger mal. C’est à la seconde étape que l’on vous montre le texte même.

**Avant de taper `yes`, vous devez avoir compris les phrases de la notice ; rien d’autre à l’écran ne l’exige.** Les assertions y figurent aussi, en Alloy, pour qu’un programme s’efforce de les mettre en défaut : vous n’avez pas à les lire. Si une phrase de la notice vous échappe, ne tapez rien et demandez à l’agent un cas plus petit.

## Pourquoi attendre n’est pas échouer

**Ce qui vous attend ne fait jamais échouer `four-loops check`.** S’il en était autrement, une phrase proposée à deux heures du matin arrêterait tout travail jusqu’à votre réveil et vous taperiez `yes` pour que l’on se remît à l’ouvrage, ce qui est la pire raison d’acquiescer.

- Le contrôle rappelle à chaque passage que quelque chose attend et donne, à la dernière ligne, la commande qui permet d’y répondre.
- **Inconvénient :** le travail qui a besoin du nouveau sens attend, ou se fait sur une supposition que vous écarterez peut-être.
- **Inconvénient :** rien, hormis votre attention, n’abrège la liste. Si elle s’allonge de semaine en semaine, c’est que les notices en disent trop ou que l’on vous interroge trop tôt.

Ce qui n’exige de vous aucune décision fait bel et bien échouer le contrôle : une notice illisible, une page qui n’est plus à jour, une importation qui franchit une cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> et une assertion mise en défaut, tant que nul ne vous a interrogé à son sujet.

## Ce qui arrête un agent et ce qui ne l’arrête pas

Ce qui suit suppose que `four-loops init` a préparé le projet. Avec [les mots seuls](../how-to/take-the-words-alone.md#savoir-ce-qui-manque), aucune modification n’est refusée et la dernière ligne du tableau vaut pour toutes les tentatives.

| Un agent tente de | Ce qui arrive |
|---|---|
| modifier une notice ou ses assertions avec les outils propres à Claude Code | Refusé par les règles d’interdiction du `.claude/settings.json` du projet, même là où four-loops n’est pas installé. Elles s’étendent aux dossiers placés immédiatement sous celui des concepts ; une notice située plus bas, telle que `src/groceries/basket/CONCEPT.md` quand les concepts sont dans `src/`, n’est protégée que par [le guichet](../reference/hook.md#à-côté-des-règles-dinterdiction) (*hook*). |
| en écrire une depuis le shell, par `sed -i`, `>`, `mv` ou `git restore` | Refusé par [le guichet](../reference/hook.md), qui lit la commande et invite l’agent à soumettre une proposition. |
| lancer `four-loops accept` ou `four-loops decline` | Refusé par le guichet et par la commande elle-même, qui exige un terminal et n’en trouve aucun. |
| écrire la notice au moyen d’un script de son cru, ou dans une session ouverte ailleurs qu’à la racine du projet, ou sans être Claude Code | **Rien ne l’arrête.** La notice est changée. |

- **Un changement que rien n’a arrêté est découvert.** `.four-loops/accepted/` garde une empreinte<sup>[📚](../lexicon.md#empreinte "digest")</sup> du texte auquel vous avez donné votre assentiment et `check` fait chaque fois la comparaison :

  ```console
  awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
  ```

- **Il est découvert, non annulé.** Tant que vous n’y avez pas regardé, des agents peuvent lire le texte changé. `git diff` montre le changement.

- **Un agent résolu à tromper pourrait contrefaire votre assentiment.** Il peut faire sur votre machine tout ce que vous y pouvez faire, par exemple lancer `accept` dans un programme qui imite un terminal. Reste git : une acceptation est un changement apporté à un fichier, dans un commit, signé si vous signez les vôtres. Celle dont vous n’avez pas souvenir n’était pas de vous.

Cette protection vise la dérive<sup>[📚](../lexicon.md#dérive "drift")</sup>, non la malveillance. Les agents à qui l’on demande quelque chose trouvent une phrase qui les gêne et ils sont obligeants. Contre cela, un refus qui dit comment s’y prendre autrement suffit presque toujours.

## Ce qui échappe à cette protection

- **Votre propre hâte.** Vous pouvez taper `yes` neuf fois sans lire : neuf acceptations n’en seront pas moins enregistrées.
- **Le code.** Votre acceptation porte sur le sens d’un mot, non sur la fidélité du programme à ce sens. Pour cela, vous avez les tests, les relectures et les cloisons.
- **Ce que nul n’a proposé.** Si une idée est entrée dans le code sans aucune notice, rien n’attend votre décision.

Les commandes sont décrites dans la référence : [acceptation](../reference/acceptance.md) et [questions](../reference/questions.md).

<!-- translates ac597a0c4c71bc1e23434b37c607ef63c87ec4d6 -->
