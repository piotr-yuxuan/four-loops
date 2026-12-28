# Ce qu’il apporte

**Trois projets ont été rangés selon leurs concepts<sup>[📚](../lexicon.md#concept "concept")</sup> avec four-loops. Dans chacun, on découvrit que des phrases ou du code disaient ce que nul n’avait voulu dire et aucun concept n’y empiète plus sur le code d’un autre.** Le premier fut récrit, le deuxième déplacé par étapes ; le troisième est four-loops même.

| Projet | Ce qui fut fait | Ce qui changea |
|---|---|---|
| [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp), Python | récrit d’après sept concepts, en deux jours | 24 708 lignes de source se réduisirent à 7 253, la moitié environ si l’on met à part les fonctionnalités abandonnées. La première réponse contient 64 % des mots attendus, contre 37 %, ou 49 % une fois ramenée à l’ancienne longueur. [Le récit complet](written-again-from-seven-ideas.md) |
| [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), Rust | rangé par étapes selon ses cinq concepts, puis récrit en son cœur | Des 37 importations entre concepts, aucune ne subsista ; tandis que le code changeait de place, en 35 commits, pas une réponse ne changea. Les sept défauts connus disparurent à la faveur des travaux menés alentour et le nouveau cœur est dix fois plus rapide. [Mesuré sur un projet public](measured-on-a-public-project.md) |
| [four-loops](https://github.com/piotr-yuxuan/four-loops), Rust | bâti d’après ses propres concepts, au nombre de huit | quatre phrases de ses propres notices furent mises en défaut quand un solveur les éprouva, puis réparées la nuit même |

## Des défauts qu’aucun test n’avait montrés

Un test vérifie ce que son auteur a compris. Dès que l’on consigne à part du code ce que *veut dire* chaque concept, des lecteurs et un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> disposent, pour juger, d’un autre étalon :

- **Des lecteurs qui ne voient que les notices<sup>[📚](../lexicon.md#notice "entry")</sup>.** Dans kb-mcp, des agents au regard neuf, qui virent les sept notices et rien du code, posèrent des questions qui firent découvrir trois défauts du nouveau programme. Pour l’un d’eux, un test tenait pour juste la mauvaise réponse.
- **Un agent qui confronte le code aux notices.** Dans kb-mcp, il releva neuf endroits où ils ne s’accordaient plus, tous réparés dans le code.
- **Des assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> sur ce que plusieurs concepts promettent ensemble.** Dans le nouveau kb-mcp, elles firent découvrir trois défauts alors que 501 tests réussissaient. On en trouva davantage à les écrire qu’à les exécuter.
- **Un solveur sur les notices mêmes.** Dans four-loops, il mit en défaut quatre phrases, prises dans huit notices.

Les deux premiers sont des compétences que fournit `four-loops init` : `cold-reader` et `reader-of-meaning`. Les assertions [s’énoncent en Alloy](../how-to/state-a-claim.md), qu’un agent écrit pour vous.

## Les agents signalent les changements de sens

Lors d’un essai sur static-sql-lineage, 53 sessions de Claude Opus 5.6 reçurent chacune une demande, avec tout ce que fournit four-loops. Dans 12 d’entre elles, l’agent vit que la demande ajoutait au sens d’un concept. Il fit le travail, écrivit la nouvelle phrase en proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> à côté de la notice et laissa au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> le soin de l’accepter. Aucun agent ne toucha à une notice que le propriétaire avait acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>.

Telle demande, par exemple, consistait à suivre une colonne à partir d’une étape de requête sans nom. La notice de *Lineage*, la filiation des colonnes, disait qu’un parcours pouvait commencer à une colonne d’une étape, « nommée par son écriture et par le nom de l’étape ». Les trois agents qui reçurent cette demande avec four-loops proposèrent tous d’ajouter ce qui vaut pour une étape sans nom : sa nature et sa place dans le fichier.

## Le code se resserre

| static-sql-lineage | 23 décembre 2026 | 26 décembre, rangé selon ses concepts | 27 décembre, son cœur récrit |
|---|---|---|---|
| Endroits où se décident dix idées, dont chacune en avait plus d’un | 32 | 24 | 17 |
| Défauts connus, sur sept | 7 | 4 | 0 |
| Tests qui réussissent | 507 sur 508 | 591 sur 591 | 861 sur 861 |
| Lignes de sa plus longue fonction | 116 | 43 | 79 |
| Lignes de code | 4 302 | 5 537 | 8 102, travaux nouveaux compris |
| `lineage`, sur neuf projets dbt publics | non chronométré | 17,7 s | 1,7 s |
| Sur leurs 1 214 modèles, ceux dont la réponse présente une lacune | non comptés | 153 | 18 |

Le programme a grandi et fait davantage : il sait désormais dire ce que plus rien n’utilise, suivre une table entière aussi bien qu’une colonne et rendre une réponse assez brève pour qu’un agent la lise. Les chiffres du temps et des lacunes, relevés par ses agents le 27 décembre, s’expliquent par la manière dont travaille le nouveau cœur. Celui-ci parcourt une seule fois chaque requête analysée, là où l’ancien recourait à l’analyse d’un moteur ; un essai d’une heure avait montré les deux gains avant que le cœur fût écrit. Une lacune est un endroit où le programme avertit qu’il manque peut-être quelque chose.

Ses agents et son propriétaire connaissaient ces idées et ces défauts dès le départ. [Le relevé complet](../../../evals/RESULTS.md) donne tous les comptes et [`evals/`](../../../evals/README.md) les programmes qui permettent de les refaire.

## Les agents gardent une idée en un seul endroit

On confia de nouveau à des agents de Claude Opus 5.6 vingt demandes, dont chacune avait un jour amené un agent à donner un second type ou une seconde règle à une idée de kb-mcp : la même demande, sur le même code, dans une copie isolée, deux fois de chaque façon. Les uns, livrés à eux-mêmes, disposaient de quelques lignes sur la nature du programme. Les autres lurent en outre, avant toute chose, la page des mots de four-loops : quelques règles générales et une ligne par concept.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/forty-agents-dark.svg">
  <img alt="Agents, sur 40, qui firent ce qu’on demandait et gardèrent l’idée en un seul endroit : 9 livrés à eux-mêmes et 21 qui avaient d’abord lu la page de four-loops." src="../diagrams/forty-agents-light.svg">
</picture>

- **La règle fut fixée d’avance.** Des tests cachés disaient si une demande était satisfaite. Un programme cherchait le doublon et, quand il ne pouvait se prononcer, on s’en remettait à des agents qui ignoraient laquelle des deux façons ils avaient sous les yeux.
- **Dans la comparaison par paires, la page l’emporta 13 fois contre 2**, selon le compte le plus strict.
- **Elle sert dès le premier jour.** Devant ces demandes, les règles générales qui ouvrent la page réussirent aussi bien à elles seules, de sorte qu’un projet y gagne avant même d’avoir beaucoup de mots.

Un second essai, mené sur un projet public en bon ordre, recourut à des demandes qui n’avaient encore égaré personne. Elles étaient trop aisées pour départager les façons de faire : un second endroit subsista dans 10 changements sur 48 avec four-loops et dans 12 sur 48 sans ses mots. [Mesuré sur un projet public](measured-on-a-public-project.md) en rend compte.

## On vous soumet les décisions sous une forme qui permet d’y répondre

Une question tient en un seul petit récit à deux issues. Dans static-sql-lineage, une fois la première formulée en termes plus simples, le propriétaire en trancha cinq en 22 minutes, chaque fois autrement que ne l’eût fait l’agent. Trois de ces cinq réponses valent encore.

## Il sait se faire oublier

| | Médiane, sur le dépôt même de four-loops |
|---|---|
| Le guichet (*hook*), lors d’une modification ou d’une commande du shell | 1 à 6 ms |
| `four-loops check`, rien n’ayant changé | 78 ms |
| `four-loops check --fresh`, toutes les assertions éprouvées de nouveau | 1,5 s |

Mesures prises le 22 décembre 2026 sur un ordinateur portable au repos, à processeur AMD Ryzen 7 7840HS.

## Ce qu’il vous demande

- **De la lecture** : une page environ par concept, que vous acceptez.
- **De l’attention, quand un sens change** : un récit de quelque 200 mots.

Vous décidez de la part que vous en prenez : [N’en prendre qu’une partie et garder vos dossiers](../how-to/take-only-a-part.md).

## Jusqu’où cela porte

Ce sont les projets d’une seule personne, menés avec un seul modèle, Claude Opus 5.6. Aucun ne fut mené une seconde fois sans four-loops : ce qui y changea n’est donc pas tout entier son fait et nul ne saurait dire quelle part lui revient. Quant à votre propre projet, seul l’usage vous l’apprendra :

- **Au bout de deux semaines, cherchez le mot à éviter dans ce qu’ont écrit vos agents.** S’il y est aussi fréquent qu’avant, retirez les mots : rien d’autre n’en dépend.
- **`four-loops journal` rapporte ce que chaque partie a dit à vos agents et ce qu’il en est advenu** ([Savoir si l’outil est utile](../how-to/find-out-whether-it-helps.md)).

<!-- translates 41e07f805129bbd66f64788e6fb29d84a556131b -->
