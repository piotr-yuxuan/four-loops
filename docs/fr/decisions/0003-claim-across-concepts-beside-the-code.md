---
status: accepted
date: 2026-12-27
decision-makers: the owner
---
# Énoncer ce que tiennent plusieurs concepts à côté du code qui les joint

## Contexte et problème

Les assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> de chaque concept<sup>[📚](../lexicon.md#concept "concept")</sup>, `CONCEPT.als`, sont éprouvées seules. Une phrase d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> peut dépendre de plus que son concept : qu’une image restaurée soit telle qu’elle était dépend de ce qu’en fait le code qui joint la corbeille aux albums. Aucune assertion d’un seul concept ne peut être mise en défaut quand ce code est faux. Dans un projet du propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup>, un outil qui suit les colonnes des requêtes SQL, une telle faute demeura jusqu’à ce qu’un lecteur la trouvât : chaque concept tenait parole et le code placé entre deux d’entre eux omettait une écriture qu’il aurait dû transmettre. Où une telle phrase peut-elle s’énoncer en assertion et qui a le droit d’écrire cette assertion ?

## Options envisagées

* rien : laisser aux tests et aux lecteurs le code qui joint les concepts
* un script que copie chaque projet et qui donne à Alloy les assertions des concepts et un fichier de plus
* un seul fichier, `TIES.als`, dans le dossier des synchronisations<sup>[📚](../lexicon.md#synchronisation "synchronization")</sup>, qui ouvre les assertions des concepts et que `four-loops check` éprouve

Et pour l’écriture de ce fichier :

* les agents l’écrivent, comme ils écrivent les tests
* le propriétaire l’accepte<sup>[📚](../lexicon.md#accepter "accept")</sup>, comme il accepte les assertions d’un concept

## Décision

Option retenue : « un seul fichier, `TIES.als` », écrit par les agents.

Le fichier fut d’abord essayé avec un script, sur deux des projets du propriétaire. Il trouva trois fautes dans l’un, dont les propres tests, quelque 500, passaient tous ; dans l’autre, une phrase qui en dit trop. En regard du script, four-loops montre le cas de telle sorte qu’on puisse le lire, fait sur le fichier les vérifications qu’il fait sur n’importe quelles assertions, conserve les verdicts jusqu’à ce qu’un texte change et consigne une mise en défaut dans le journal<sup>[📚](../lexicon.md#journal "journal")</sup> ; aucun projet, enfin, ne copie un script qui sache où four-loops garde Alloy.

Les agents l’écrivent parce qu’il dit ce que fait le code, de sorte qu’il change avec le code. Seules les phrases qu’il cite sont au propriétaire et chacune doit figurer dans une notice. Une assertion qui y est mise en défaut n’est pas une question pour le propriétaire, car les deux issues<sup>[📚](../lexicon.md#issue "ending")</sup> d’une telle question, qu’il manque quelque chose aux assertions ou que la phrase en dise trop, sont fausses l’une et l’autre là où c’est le code qui est faux.

### En quoi il diffère d’un second fichier d’Alloy pour le comportement

[La page qui propose celui-ci](0002-behaviour-in-a-second-alloy-file.md) veut un modèle d’un seul acte à travers le temps, à côté des concepts, et lui reproche qu’aucune vérification ne lie les deux : un mot renommé dans un concept garde son ancien nom dans le modèle. Le fichier dont il s’agit ici n’énonce rien d’un concept une seconde fois. Il ouvre les assertions mêmes, de sorte qu’un mot qui y est renommé fait ici échouer le contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>. Enfin, il ne connaît pas le temps, non plus qu’aucune assertion. Cette proposition-là reste ouverte et rien ici n’y répond.

### Conséquences

* Pour : une phrase du propriétaire peut être éprouvée là où elle est tenue, entre les concepts aussi.
* Pour : écrire le fichier oblige quelqu’un à lire chaque endroit où un concept remet quelque chose à un autre. La plus grande part de ce que trouva l’essai fut vue alors, avant qu’Alloy ne s’exécutât.
* Contre : le fichier est écrit à la main d’après le code et rien ne compare les deux. Quand le code change et que le fichier ne change pas, l’assertion tient ; le programme, peut-être pas.
* Contre : un agent qui veut qu’un contrôle passe peut affaiblir le fichier et seul le diff le montre.
* Contre : il est facile de mal l’écrire. Les trois fausses alertes de l’essai étaient toutes des étourderies du fichier. C’est pourquoi le guide demande, pour chaque chose remise, une commande qui l’omette et qui trouve une promesse rompue.
* Contre : `four-loops accept` éprouve les assertions du concept seul ; qu’une proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> mette en défaut une assertion entre concepts, c’est `four-loops check` qui le dit, avant que le propriétaire ne soit interrogé.

<!-- translates bb63cee01d83837e6893f205d58768d363f415fa -->
