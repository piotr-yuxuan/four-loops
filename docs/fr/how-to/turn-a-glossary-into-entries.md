# Changer un glossaire en notices

Au terme de ce guide, les définitions du glossaire de votre projet se trouveront dans des [notices](../reference/entry.md) que vous aurez acceptées<sup>[📚](../lexicon.md#accepter "accept")</sup>, nulle idée ne sera définie en deux endroits et un test qui lit le glossaire passera encore. Suivez ce guide quand un fichier tel que `docs/concepts.md`, ou une partie d’`AGENTS.md`, dit déjà quelles sont les idées du projet. La séance est celle de [Trouver les concepts d’un projet](find-a-projects-concepts.md) : lisez d’abord cette page-là, puisque celle-ci ne donne que ce qui en diffère.

L’exemple est `groceries`, dont le `docs/concepts.md` définit *basket*, le panier, *pantry*, le garde-manger, et *order*, la commande. Les premières lignes de son `AGENTS.md` y renvoient tous les agents.

À tout moment, un seul texte compte pour un concept<sup>[📚](../lexicon.md#concept "concept")</sup> :

```mermaid
flowchart LR
  G["Le glossaire compte et une proposition attend"] -->|"vous acceptez"| E["La notice compte et le glossaire garde un lien et la liste des types"]
  E -->|"son code passe dans son dossier"| F["La notice compte et le dossier dit quels types sont les siens"]
```

## Faire reporter les définitions

Tapez `/concept-design`, comme pour toute séance. L’agent ne vous demande pas de liste de mots. Il reporte chaque définition, avec les mots du glossaire, dans la proposition<sup>[📚](../lexicon.md#proposition "proposal")</sup> d’une notice<sup>[📚](../lexicon.md#notice "entry")</sup> et ne vous interroge que sur ce que le glossaire laisse en suspens, contredit ou omet.

Une notice n’est pas disposée comme un glossaire ; cherchez donc chaque chose à sa nouvelle place :

| Le glossaire contient | Sa nouvelle place |
|---|---|
| ce qu’est une chose : « une commande est ce que quelqu’un a acheté » | sur la ligne de son mot, sous *Words to use* : `- order: what somebody has bought` |
| ce à quoi elle sert, dont souvent il ne dit rien | sous *Purpose* ; si le glossaire ne l’a jamais dit, la phrase est de l’agent, qui vous en avertit |
| une liste des types ou des fonctions du code | elle reste dans le glossaire : elle n’a pas sa place dans une notice |
| des scénarios, l’un après l’autre | ils restent dans le glossaire, hormis le seul dont la notice fait le récit |

## Lire ce qui fut abrégé, puis accepter

Lisez le dernier message de l’agent en regard de l’ancien glossaire avant de lancer `four-loops accept`, qui vous montre la notice et non le glossaire :

- **Les phrases qu’il a abrégées ou omises.** Une notice est plus courte qu’une longue définition ;
- **Les buts**, avec le plus grand soin : ils peuvent être nouveaux pour vous.

## Ôter les définitions du glossaire

Une fois que vous avez accepté une notice, faites ôter du glossaire la définition correspondante, avec les mots à employer et à éviter, et mettre à la place un lien vers la notice, ici vers `src/groceries/order/CONCEPT.md`. Dans le même commit, faites changer chaque ligne d’`AGENTS.md` qui mène à l’ancienne définition : le dernier message de l’agent les énumère. Sinon, l’agent suivant qui cherche ce qu’est une commande trouve deux réponses.

## Quand un test lit le glossaire

Supposez que `docs/concepts.md` énumère aussi les types de chaque concept et qu’un test refuse un type qui n’y figure pas :

```python
def test_every_type_belongs_to_a_concept(self):
    listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
    for file in Path("src/groceries").rglob("*.py"):
        for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
            self.assertIn(name, listed, file)
```

Si vous procédez concept par concept, le test passe après chaque étape :

1. **Tant que la notice d’*Order* attend, ne changez rien.** C’est le glossaire qui compte et le test le lit comme avant.
2. **Une fois que vous l’avez acceptée, ôtez la définition d’*Order* et laissez la liste de ses types.** Le code n’a pas bougé et cette liste est encore seule à dire quels types font partie d’*Order*, `CartTransaction` et `PurchaseStatus` entre autres.
3. **Quand le code d’*Order* [passe dans son dossier](bring-existing-code-under-its-concepts.md), ôtez ses types de la liste.** Le dossier dit maintenant à qui ils appartiennent. Changez le test dans le même commit, afin qu’il croie le dossier sur parole :

   ```python
   def test_every_type_belongs_to_a_concept(self):
       listed = re.findall(r"`(\w+)`", Path("docs/concepts.md").read_text())
       for file in Path("src/groceries").rglob("*.py"):
           if (file.parent / "CONCEPT.md").exists():
               continue
           for name in re.findall(r"^class (\w+)", file.read_text(), re.MULTILINE):
               self.assertIn(name, listed, file)
   ```

Vous n’aurez à changer le test qu’une fois, avec le premier concept déplacé. Une fois le dernier déplacé, le glossaire contient ses scénarios et ce qui n’appartient à aucun concept. Si votre code reste dans des [strates](in-a-project-cut-into-layers.md), les types extérieurs au domaine restent à jamais sur la liste ; le glossaire demeure donc, lui aussi.

## Voir aussi

- [Changer le sens d’un concept](change-what-a-concept-means.md) : ce qu’emporte votre assentiment et comment décliner<sup>[📚](../lexicon.md#décliner "decline")</sup> ;
- [La notice d’un concept](../reference/entry.md) : chaque section et ce qu’elle contient.

<!-- translates 54e43ec9f268d7fcf0db9a543d5a4f654824fb35 -->
