# Chercher les idées qui ont dérivé

Au terme de ce guide, vous saurez où le code de votre projet s’est éloigné du sens de ses notices<sup>[📚](../lexicon.md#notice "entry")</sup> sans qu’aucun nom le montre : une idée sous deux noms, deux idées sous un même nom, ou une idée qu’aucune notice n’énonce. Ce qu’une notice décide déjà sera réparé et cinq questions au plus vous attendront. Suivez ce guide quand l’occasion s’en présente :

- Une seconde sorte de chose est venue s’ajouter à la première, tel un panier partagé entre deux personnes, à côté du vôtre ;
- Une migration a pris fin, durant laquelle l’ancien code a cohabité avec le nouveau ;
- Vous lisez le code ou ses messages et n’y reconnaissez plus les idées de vos notices.

N’en faites pas une habitude : par routine, une telle lecture ne trouve guère que des fonctions auxiliaires et des lignes répétées. Pour savoir qui porte un mot en particulier, `four-loops ask <word>` répond sur-le-champ. Le code doit être en Rust, en Python ou en Clojure, seuls langages dont four-loops lise les noms, et le projet doit avoir des notices, puisque c’est à elles que l’on compare le code. S’il n’en a aucune, [trouvez d’abord ses concepts](find-a-projects-concepts.md).

L’exemple est `groceries`, un programme à un seul panier. Depuis peu, il permet à deux personnes d’en partager un. Un agent a écrit `BasketV2` à côté du `Basket` existant, de peur de le casser : aucun mot n’est fautif, aucune cloison<sup>[📚](../lexicon.md#cloison "wall")</sup> n’est franchie ; pourtant, une seule idée a maintenant deux types.

## Lancer la lecture

Validez votre travail, lancez Claude Code à la racine du projet et tapez :

```text
/reader-of-meaning
```

Si Claude Code ne connaît pas la compétence, `four-loops init` [la donne](update-what-init-gave.md) à un projet préparé avant qu’elle n’existât.

Vous pouvez laisser la session travailler seule, tandis qu’un agent cherche et qu’un autre plaide contre ce que le premier a trouvé :

```mermaid
flowchart TD
  L["Un agent lit les notices et tous les noms, puis donne ce qu’il a trouvé"] --> A{"Un second agent plaide contre chaque trouvaille. Tient-elle ?"}
  A -->|"non"| D["Écartée"]
  A -->|"oui"| E{"Une notice dit-elle déjà ce qui est juste ?"}
  E -->|"oui"| M["La session répare le code"]
  E -->|"non"| Q["Une question pour vous, cinq au plus"]
```

<details><summary>Ce que lisent les deux agents et ce qu’il en coûte</summary>

Le premier lit toutes vos notices, puis la liste de tous les noms de premier niveau, que vous pouvez afficher vous-même :

```console
$ four-loops ask
...
src/groceries/basket/__init__.py:12 class Basket Basket
src/groceries/order/shared_shopping.py:9 class BasketV2 Order
...
```

Il n’ouvre le code que là où un nom le fait douter et pour les types qui décident de quelque chose. Le second reçoit les trouvailles et plaide d’après le code. Le coût croît avec la taille du projet et n’a pas encore été mesuré.

</details>

## Lire ce qui fut réparé

Lisez `git diff` avant de valider. La session vous dit ce qu’elle a réparé sans vous consulter, ce qu’elle ne fait que là où l’une de vos notices dit déjà ce qui est juste. Quand il y faut plus de quelques lignes, elle se borne à dire ce qu’il y a à faire.

## Répondre

Prenez quand il vous plaît les questions que nomme la session, l’une après l’autre, dans la boîte de dialogue de Claude. Chacune est un petit cas à deux issues<sup>[📚](../lexicon.md#issue "ending")</sup>. Il se peut qu’il n’y en ait aucune, et c’est une bonne réponse :

```text
/open-questions
```

[Répondre à une question](answer-a-question.md) dit comment faire, y compris dans un terminal. Une réponse peut changer une notice, qui attend alors votre acceptation<sup>[📚](../lexicon.md#accepter "accept")</sup>, ou le code seul, qu’un agent accorde ensuite à ce que vous avez dit.

## Voir aussi

- [Conseils sur les noms](../reference/advice.md) : ce qu’on dit d’un mot à un agent et la liste de tous les noms ;
- [Changer le sens d’un concept](change-what-a-concept-means.md) : quand une réponse change une notice.

<!-- translates ffcd6bfa2bbc4de5610951bef807779a7a8ac682 -->
