# Dans un projet découpé en strates

Au terme de ce guide, chaque concept<sup>[📚](../lexicon.md#concept "concept")</sup> a son dossier à l’intérieur de l’une de vos strates et votre propre test des strates passe comme auparavant. Ce guide vous sert quand votre projet a ses propres règles sur la place du code : un dossier pour ses idées, un pour ses cas d’utilisation, un pour ce qui touche au disque. Suivez-le avant de [chercher les concepts](find-a-projects-concepts.md), jusqu’à la section qui déplace le code.

L’exemple est `groceries`, un programme en Python qui remplit des paniers d’articles :

```text
src/groceries/__init__.py
src/groceries/domain/basket.py
src/groceries/domain/item.py
src/groceries/use_cases/fill_basket.py
src/groceries/infrastructure/shop_api.py
tests/test_layers.py
```

`domain/` n’importe rien du programme que lui-même. `use_cases/` importe les deux autres. L’`AGENTS.md` du projet le dit et son test astreint chaque module à une strate :

```python
LAYERS = {"domain", "use_cases", "infrastructure"}


class Layers(unittest.TestCase):
    def test_every_module_lies_in_a_layer(self):
        package = Path("src/groceries")
        found = {file.relative_to(package).parts[0] for file in package.rglob("*.py")}
        self.assertEqual(found - LAYERS, {"__init__.py"})
```

Voici où vous allez. Les strates demeurent, les dossiers des concepts se trouvent dans le domaine et les cas d’utilisation les relient. Chaque flèche est une importation et les cloisons<sup>[📚](../lexicon.md#cloison "wall")</sup> refusent celle qui se termine par une croix :

```mermaid
flowchart LR
  subgraph uses["use_cases/, les synchronisations"]
    fill["fill_basket.py"]
  end
  subgraph infra["infrastructure/, hors des cloisons"]
    api["shop_api.py"]
  end
  subgraph domain["domain/, les concepts"]
    basket["basket/"]
    item["item/"]
    shared["shared/"]
  end
  fill --> basket
  fill --> api
  api --> item
  basket --x|"franchit une cloison"| item
  basket --> shared
```

## Voir où les deux sont en désaccord

Lisez ce qu’affiche `four-loops init`. Elle ne sait pas lire vos règles et prend donc le paquet pour le dossier des concepts :

```console
$ four-loops init python
...
Concepts are to live in `src/groceries/`, reactions between them in `src/groceries/syncs/`, shared names in `src/groceries/shared/`, as `four-loops.toml` and the page in `AGENTS.md` now say. Where your project has rules of its own on where code goes, set the three paths by them, then run `four-loops init python` again.
...
```

Un agent qui obéirait à la page des mots mettrait le code d’*Item*, l’article, dans `src/groceries/item/` et votre propre test le refuserait.

## Donner une strate à chaque chemin

Ouvrez `four-loops.toml` et réglez ses trois chemins sur des dossiers que vos règles admettent :

| Chemin | Réglez-le sur | Parce que |
|---|---|---|
| `concepts` | la strate du domaine | c’est là que vos idées se trouvent déjà |
| `syncs` | la strate des cas d’utilisation | un cas d’utilisation est ce qui relie deux idées et lui seul peut les importer toutes deux |
| `shared` | le dossier des valeurs simples du domaine, s’il en a un | un nom ou un chemin, qui n’a pas de sens à lui, peut servir à tous les concepts |

`groceries` n’a pas encore de dossier de valeurs simples. Il en nomme un à l’intérieur du domaine, qui n’a pas besoin d’exister avant que quelque chose y aille :

```toml
concepts = "src/groceries/domain"
syncs = "src/groceries/use_cases"
shared = "src/groceries/domain/shared"
```

Relancez ensuite `init`. Elle récrit la page et dit à Claude Code d’empêcher les agents d’écrire les notices<sup>[📚](../lexicon.md#notice "entry")</sup> à cet endroit :

```console
$ four-loops init python
...
completed: .claude/settings.json
...
completed: AGENTS.md
...
$ four-loops check
claims: none
walls: 3 files and 3 imports read, 2 files in no concept's folder: src/groceries/domain/basket.py, src/groceries/domain/item.py
passed; nothing awaits the owner
```

<details><summary>Quelques notices sont déjà là</summary>

Déplacez aussi leurs dossiers, `git mv src/groceries/item src/groceries/domain/item`, puis lancez `four-loops page`.

</details>

## Faire dire une seule chose à la page et à vos propres règles

Lisez l’un après l’autre, comme le fait un agent, les deux textes qu’`AGENTS.md` contient à présent sur la place du code : vos règles, puis la page des mots, entre ses deux repères<sup>[📚](../lexicon.md#repère "marker")</sup>. La page dit :

```text
- No concept's folder imports another's. A reaction between concepts lives in `src/groceries/use_cases/`; a name, a path or
  another value without meaning lives in `src/groceries/domain/shared/`.
```

Elle ne parle jamais d’`infrastructure/`, ni de ce qu’une strate peut importer. Vos règles en parlent et restent en vigueur. Ne changez rien entre les repères, puisque la prochaine commande `four-loops page` le récrirait. Ajoutez à votre propre texte ce qui relie les deux :

```markdown
Every module lies in a layer of `src/groceries/`: `domain/`, `use_cases/` or `infrastructure/`.
`domain/` imports nothing of the other two. Within it, each concept has its folder, as the page below says.
```

Regardez ensuite les outils qui font respecter vos règles. Le test ci-dessus n’a pas besoin de changer. Deux sortes en ont besoin :

- **Celui qui énumère les modules du domaine par `domain/*.py`** doit regarder aussi dans ses dossiers, `domain/**/*.py` ;
- **Celui qui nomme un module d’après son fichier** doit prendre `domain/item/__init__.py` pour le module `item`.

## Déplacer le code, un concept à la fois

[Trouvez les concepts](find-a-projects-concepts.md) et acceptez-les. *Basket*, le panier, et *Item* ont alors leurs notices dans `src/groceries/domain/basket/` et `src/groceries/domain/item/`, chacune à côté de son code :

```console
$ four-loops check
note: wall: src/groceries/domain/basket.py: the code of basket is not in its folder yet: 1 of its imports will cross a wall once it is src/groceries/domain/basket/__init__.py
note: wall: src/groceries/domain/item.py: the code of item is not in its folder yet: 0 of its imports will cross a wall once it is src/groceries/domain/item/__init__.py
...
passed; nothing awaits the owner
```

Déplacez celui qui n’a aucune importation à réparer :

```console
$ git mv src/groceries/domain/item.py src/groceries/domain/item/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
```

C’est toujours `groceries.domain.item` pour qui l’importe ; aucune importation qui y mène ne change donc et votre test des strates passe. Les importations relatives du fichier lui-même, s’il en a, gagnent chacune un point : `from .shared import name` devient `from ..shared import name`. Seule la part d’*Item* qui revient au domaine a changé de place. Demander un article au magasin reste dans `infrastructure/`.

Déplacez ensuite *Basket*, qui a une importation à réparer :

```console
$ git mv src/groceries/domain/basket.py src/groceries/domain/basket/__init__.py
$ four-loops page
written: .four-loops/walls/import-linter.ini
...
$ four-loops check
error: wall: src/groceries/domain/basket/__init__.py:1: `groceries.domain.item.Item` crosses the wall between basket and item. ...
...
```

Vos strates n’y trouvaient rien à redire, puisque les deux fichiers sont dans le domaine. La cloison est plus fine : elle demande si un panier a besoin de savoir ce qu’est un article. Ce panier-ci demande seulement s’il contient déjà l’article ; il peut donc contenir n’importe quoi et l’importation s’en va :

```python
class Basket[Item]:
    def __init__(self):
        self.items: list[Item] = []

    def put(self, item: Item):
        if item not in self.items:
            self.items.append(item)
```

Le cas d’utilisation, qui connaît l’un et l’autre, y met des articles comme avant. [Réparer une importation qui franchit une cloison](mend-an-import-that-crosses-a-wall.md) contient les autres cas. [Ranger du code existant sous ses concepts](bring-existing-code-under-its-concepts.md) dit comment poursuivre de là et quand s’arrêter.

## Garder votre propre contrôle des strates

Lancez-le à côté de `four-loops check` : aucun des deux ne fait le travail de l’autre. Avec ces chemins, les cloisons tiennent à l’intérieur du domaine ainsi qu’entre le domaine et les cas d’utilisation :

| Une importation | Les cloisons | Vos propres règles |
|---|---|---|
| d’un concept vers un autre | la refusent | peuvent l’admettre : tous deux sont dans le domaine |
| d’un concept vers un cas d’utilisation | la refusent | la refusent aussi |
| d’un concept vers `infrastructure/` | n’en disent rien : ce dossier n’est celui d’aucun concept | la refusent |
| d’un cas d’utilisation vers quoi que ce soit | l’admettent | décident |
| d’`infrastructure/` vers quoi que ce soit | ne la lisent pas : le dossier n’est sous aucun des trois chemins | décident |

Le compte du contrôle<sup>[📚](../lexicon.md#contrôle "check")</sup>, `3 files and 3 imports read` (3 fichiers et 3 importations lus), omet `infrastructure/` pour la même raison et [le guichet (*hook*)](../reference/hook.md) ne dit rien d’un nom qu’un agent y ajoute. `four-loops ask`, elle, lit ce dossier :

```console
$ four-loops ask item
*Item* (src/groceries/domain/item/) owns *Item*: know an item again, whatever the shop calls it
names that hold it (methods and constants are not read):
src/groceries/domain/item/__init__.py:1: item (file, in Item)
src/groceries/domain/item/__init__.py:5: Item (class, in Item)
src/groceries/infrastructure/shop_api.py:6: fetch_item (function)
```

## Décider s’il faut aller plus loin

Vous pouvez vous arrêter là pour de bon. Ce que chaque idée veut dire se trouve en un seul endroit ; ce que chaque idée demande au magasin se trouve encore en un autre. Dans le doute, gardez les strates : les notices, leurs assertions<sup>[📚](../lexicon.md#assertion "claim")</sup> et les questions vous servent aussi bien d’une manière que de l’autre.

<details><summary>Ce qu’il en coûte de donner à chaque concept un seul dossier à travers les strates</summary>

`src/groceries/item/` contiendrait ce qu’est un article et la manière dont on le demande au magasin. Quiconque change une idée la trouve alors tout entière rassemblée et les cloisons la voient tout entière. Il en coûte plus que de suivre ce guide :

- Toute importation de ce qui se déplace change, dans le code et dans les tests ;
- Les règles sur les strates, ainsi que ce qui y astreint le projet, sont à récrire pour l’intérieur de chaque dossier ;
- Un fichier qui sert plusieurs concepts, comme celui qui ouvre la base de données, doit être divisé ou trouver une place au-dehors.

C’est aussi défaire une décision que quelqu’un prit pour une raison. Aucun agent ne devrait s’en charger de lui-même, ni parce que la page semble le demander : c’est au propriétaire<sup>[📚](../lexicon.md#propriétaire "owner")</sup> du projet d’en décider.

</details>

## Voir aussi

- [Les cloisons entre les concepts](../reference/walls.md) : ce qui peut importer quoi et quelles importations sont lues ;
- [Réglages](../reference/settings.md) : les trois chemins.

<!-- translates 4ef48ce246f93758af6a290a990eaec5af9a4f5d -->
