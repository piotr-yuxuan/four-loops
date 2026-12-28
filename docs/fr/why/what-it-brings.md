# Ce qu’il apporte

**Trois projets ont été rangés selon leurs concepts<sup>[📚](../lexicon.md#concept "concept")</sup> avec four-loops. Dans chacun, des phrases ou du code se trouvèrent dire une chose que nul n’avait voulue et le code d’aucun concept n’entre plus dans celui d’un autre.** L’un fut récrit, le deuxième déplacé pas à pas ; le troisième est four-loops même.

| Projet | Ce qui fut fait | Ce qui changea |
|---|---|---|
| [kb-mcp](https://github.com/piotr-yuxuan/kb-mcp), Python | récrit d’après sept concepts, en deux jours | 24 708 lignes de source en devinrent 7 253, la moitié environ si l’on met à part les fonctionnalités abandonnées. La première réponse contient 64 % des mots attendus, contre 37 %, ou 49 % à l’ancienne longueur. [Toute l’histoire](written-again-from-seven-ideas.md) |
| [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), Rust | rangé selon ses cinq concepts, pas à pas, puis son cœur récrit | De 37 importations entre concepts, il n’en resta aucune ; tandis que le code changeait de place, en 35 commits, pas une réponse ne changea. Les sept défauts connus disparurent avec le travail d’alentour et son nouveau cœur est dix fois plus rapide. [Mesuré sur un projet public](measured-on-a-public-project.md) |
| [four-loops](https://github.com/piotr-yuxuan/four-loops), Rust | bâti d’après ses huit propres concepts | quatre phrases de ses propres notices furent mises en défaut quand un solveur les éprouva, puis réparées la nuit même |

## Des défauts qu’aucun test n’avait montrés

Un test vérifie ce que son auteur a compris. Ce que chaque concept *veut dire*, consigné à part du code, donne à des lecteurs et à un solveur<sup>[📚](../lexicon.md#solveur "solver")</sup> autre chose d’après quoi juger :

- **Des lecteurs qui ne voient que les notices<sup>[📚](../lexicon.md#notice "entry")</sup>.** Dans kb-mcp, des agents neufs, qui virent les sept notices et rien du code, posèrent des questions qui menèrent à trois défauts du nouveau programme. Pour l’un d’eux, un test tenait pour juste la mauvaise réponse.
- **Un agent qui confronte le code aux notices.** Dans kb-mcp, il trouva neuf endroits où les deux s’étaient séparés, tous réparés dans le code.
- **Des assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> sur ce que plusieurs concepts promettent ensemble.** Dans le nouveau kb-mcp, elles menèrent à trois défauts tandis que 501 tests passaient. On en découvrit davantage à les écrire qu’à les exécuter.
- **Un solveur sur les notices mêmes.** Dans four-loops, il mit en défaut quatre phrases de huit notices.

Les deux premiers sont des compétences que donne `four-loops init` : `cold-reader` et `reader-of-meaning`. Les assertions [s’énoncent en Alloy](../how-to/state-a-claim.md), qu’un agent écrit pour vous.

## Les agents disent quand un sens change

Lors d’un essai sur static-sql-lineage, 53 sessions de Claude Opus 5.6 reçurent chacune une demande, avec tout ce que donne four-loops. Dans 12 d’entre elles, l’agent vit que ce qu’on demandait ajoutait au sens d’un concept. Il fit le travail, écrivit la nouvelle phrase en proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> à côté de la notice et la laissa attendre que le propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> l’acceptât. Aucun ne toucha à une notice que le propriétaire avait acceptée<sup>[📚](../lexicon.md#accepter "accept")</sup>.

Une demande, par exemple, était de suivre une colonne à partir d’une étape de requête qui n’a pas de nom. La notice de *Lineage*, la filiation des colonnes, disait qu’un parcours pouvait commencer à une colonne d’une étape, « nommée par son écriture et par le nom de l’étape ». Les trois agents qui reçurent cette demande avec four-loops proposèrent tous d’ajouter ce qui vaut pour une étape sans nom : sa nature et sa place dans le fichier.

## Le code se rassemble

| static-sql-lineage | 23 décembre 2026 | 26 décembre, rangé selon ses concepts | 27 décembre, son cœur récrit |
|---|---|---|---|
| Endroits qui décident de dix idées, dont chacune en avait plus d’un | 32 | 24 | 17 |
| Défauts connus, sur sept | 7 | 4 | 0 |
| Tests qui passent | 507 sur 508 | 591 sur 591 | 861 sur 861 |
| Lignes de sa plus longue fonction | 116 | 43 | 79 |
| Lignes de code | 4 302 | 5 537 | 8 102, travaux nouveaux compris |
| `lineage`, sur neuf projets dbt publics | non chronométré | 17,7 s | 1,7 s |
| De leurs 1 214 modèles, ceux dont la réponse présente une lacune | non comptés | 153 | 18 |

Il a grandi et fait davantage : il sait dire désormais ce dont plus rien ne se sert, suivre une table entière aussi bien qu’une colonne et garder une réponse assez brève pour qu’un agent la lise. Le temps et les lacunes, relevés par ses agents le 27 décembre, tiennent à la manière dont travaille le nouveau cœur. Celui-ci parcourt une seule fois chaque requête analysée, là où l’ancien appelait l’analyse d’un moteur ; un essai d’une heure avait montré les deux gains avant que le cœur fût écrit. Une lacune est un endroit où le programme dit qu’il manque peut-être quelque chose.

Ses agents et son propriétaire connaissaient ces idées et ces défauts dès le départ. [Le relevé complet](../../../evals/RESULTS.md) donne tous les comptes et [`evals/`](../../../evals/README.md) les programmes qui les refont.

## Les agents gardent une idée en un seul endroit

Vingt demandes, dont chacune avait un jour amené un agent à donner un second type ou une seconde règle à une idée de kb-mcp, furent de nouveau confiées à des agents de Claude Opus 5.6 : la même demande, sur le même code, dans une copie isolée, deux fois de chaque façon. Les uns, livrés à eux-mêmes, avaient quelques lignes sur ce qu’est le programme. Les autres lurent aussi, d’abord, la page des mots de four-loops : quelques règles générales et une ligne pour chaque concept.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/forty-agents-dark.svg">
  <img alt="Agents, sur 40, qui firent ce qu’on demandait et gardèrent l’idée en un seul endroit : 9 livrés à eux-mêmes et 21 qui avaient d’abord lu la page de four-loops." src="../diagrams/forty-agents-light.svg">
</picture>

- **La règle fut fixée d’avance.** Des tests cachés disaient si une demande était satisfaite. Un programme cherchait la seconde chose et ce qu’il ne pouvait dire alla à des agents qui ignoraient laquelle des deux façons ils avaient sous les yeux.
- **Paire contre paire, la page l’emporta 13 fois contre 2**, selon le compte le plus strict.
- **Elle sert dès le premier jour.** Devant ces demandes, les règles générales qui ouvrent la page firent autant à elles seules, de sorte qu’un projet y gagne avant d’avoir beaucoup de mots.

Un second essai, sur un projet public en bon ordre, prit des demandes devant lesquelles nul ne s’était encore écarté. Elles étaient trop aisées pour départager les façons : un second endroit fut laissé dans 10 changements sur 48 avec four-loops et dans 12 sur 48 sans ses mots. [Mesuré sur un projet public](measured-on-a-public-project.md) en rend compte.

## Les décisions vous parviennent sous une forme à laquelle vous pouvez répondre

Une question est une seule petite histoire à deux issues. Dans static-sql-lineage, une fois la première mise en mots plus simples, le propriétaire en trancha cinq en 22 minutes, chaque fois autrement que ne l’eût fait l’agent. Trois des cinq tiennent encore.

## Il ne se met pas en travers du chemin

| | Médiane, sur le dépôt même de four-loops |
|---|---|
| Le guichet (*hook*), à une modification ou à une commande du shell | 1 à 6 ms |
| `four-loops check`, rien n’ayant changé | 78 ms |
| `four-loops check --fresh`, toutes les assertions éprouvées de nouveau | 1,5 s |

Un ordinateur portable au repos, à processeur AMD Ryzen 7 7840HS, le 22 décembre 2026.

## Ce qu’il vous demande

- **Votre lecture** : une page environ pour chaque concept, que vous acceptez.
- **Votre attention, quand un sens change** : une histoire de quelque 200 mots.

Vous décidez de la part que vous en prenez : [N’en prendre qu’une partie et garder vos dossiers](../how-to/take-only-a-part.md).

## Jusqu’où cela porte

Ce sont les projets d’une seule personne, menés avec un seul modèle, Claude Opus 5.6. Aucun ne fut mené une seconde fois sans four-loops : ce qui y changea n’est donc pas tout entier son fait et nul ne saurait dire quelle part l’est. Pour votre propre projet, seul l’usage le dira :

- **Au bout de deux semaines, cherchez le mot à éviter dans ce qu’ont écrit vos agents.** S’il y est aussi fréquent qu’avant, retirez les mots : rien d’autre n’en dépend.
- **`four-loops journal` rapporte ce que chaque partie a dit à vos agents et ce qu’il en est advenu** ([Savoir si l’outil est utile](../how-to/find-out-whether-it-helps.md)).

<!-- translates 41e07f805129bbd66f64788e6fb29d84a556131b -->
