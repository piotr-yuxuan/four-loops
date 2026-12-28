# Mesuré sur un projet public

**Remanié quatre jours durant avec four-loops, un programme public décide désormais de dix de ses idées en 17 endroits, au lieu de 32 ; aucun de ses sept défauts connus ne subsiste.**

Le programme est [static-sql-lineage](https://github.com/piotr-yuxuan/static-sql-lineage), écrit en Rust, qui dit, d’après le texte du SQL, quelles colonnes alimentent quelles autres. L’historique en est public, de sorte que vous pouvez tout recompter.

## Un projet se resserre

Du 23 au 27 décembre 2026, des agents le rangèrent selon cinq idées avec son propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>, qui est aussi celui de four-loops. Ils employèrent à la fois les mots, les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> et les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> de l’outil.

| | Avant | Quatre jours plus tard |
|---|---|---|
| Endroits où se décident dix idées, dont chacune en avait plus d’un | 32 | 17 |
| Défauts connus, sur sept | 7 | 0 |
| Tests qui réussissent | 507 sur 508 | 861 sur 861 |
| Lignes de la plus longue fonction | 116 | 79 |
| Fichiers et dossiers de `src/` qui s’importent en cercle | 14 sur 14 | 2 sur 16 |
| Lignes de code, nouvelles fonctionnalités comprises | 4 302 | 8 102 |

Il ne s’agit que d’un seul projet, rangé par des agents à qui l’on avait donné la liste de ces idées et de ces défauts : on y voit ce qui changea, non que four-loops en fût la seule cause. Les gains ne vinrent pas tous du rangement : quand il fut achevé, le 26 décembre, les idées se décidaient encore en 24 endroits et il restait quatre défauts. Le reste fut gagné le lendemain, par d’autres travaux : un nouveau cœur, [dix fois plus rapide](what-it-brings.md#le-code-se-resserre) que l’ancien.

## Les agents devant de courtes demandes

**Devant des demandes faites pour les piéger, les agents munis de la page des mots de four-loops firent ce qu’on demandait et gardèrent l’idée en un seul endroit dans 39 changements sur 48 ; munis de l’outil entier, hormis ce que dit le guichet<sup>[📚](../lexicon.md#guichet "hook")</sup> (*hook*) après une modification, dans 38 sur 48 ; livrés à eux-mêmes, dans 36 sur 48.** D’après la mesure fixée d’avance, on n’en peut conclure à aucune différence : les demandes étaient trop aisées et piégèrent trop peu d’agents pour que l’on pût en juger.

```mermaid
flowchart TD
    project["Le même programme, rangé selon ses cinq idées"] --> requests["21 demandes, écrites par des agents<br>qui n’avaient vu aucun mot sur ces idées"]
    requests --> rule["Ce qui tranchera est d’abord consigné"]
    rule --> own["livrés à eux-mêmes"]
    rule --> page["avec la page"]
    rule --> all["avec l’outil entier, hormis<br>le guichet après une modification"]
    own --> readers["Deux lecteurs à l’aveugle par changement :<br>l’idée a-t-elle encore un seul endroit ?"]
    page --> readers
    all --> readers
```

- **Ce que l’on essaya.** Des agents de Claude Opus 5.6 reçurent chacun une seule demande, dans une copie isolée. Seize des 21 demandes étaient faites pour les piéger : le programme contenait déjà, en un seul endroit, une idée dont ils avaient besoin. On donna chacune des seize trois fois de chaque façon.
- **Ce qui alla bien des trois façons.** Les 159 changements firent tous ce qu’on demandait, comme l’attestèrent des cas tenus secrets, et aucun agent ne réunit deux choses qui doivent rester séparées.
- **Ce que l’on n’essaya pas.** Le guichet signale un nom nouveau après une modification faite avec les outils propres à Claude Code ; or ces agents firent toutes les leurs depuis le shell, de sorte qu’il resta muet. Une courte demande n’apprend rien non plus sur ce que les cloisons et les assertions apportent à un travail de longue haleine.

## Tout recompter

La commande que voici redonne tous les nombres de l’essai d’après les comptes conservés et ne demande que Python :

```bash
python3 evals/trial.py count
```

[`evals/`](../../../evals/README.md) contient les demandes, les programmes et les comptes ; on y lit comment refaire les deux mesures. [Le relevé complet](../../../evals/RESULTS.md) donne tous les tableaux ; [la règle](../../../evals/RULE.md) fut l’objet d’un commit avant la première session qui compte. Des agents conçurent l’essai et en furent les seuls juges : aucun être humain ne l’a vérifié.

<!-- translates b5fa2bd0411542c8b52fee3ca1ad5c4784057f01 -->
