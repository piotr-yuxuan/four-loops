# Find a project's concepts

At the end of one sitting with a coding agent, your project has a few [entries](../reference/entry.md), one for each of its ideas,
and they wait for your yes. The sitting takes about an hour. You need it when the project has no entry yet, be it new or full of
code.

Three cases have a guide of their own:

- **The project has entries, and lacks one**: [add a concept](add-a-concept.md).
- **It has a glossary already**, such as `docs/concepts.md`: read the sitting below, then [turn a glossary into
  entries](turn-a-glossary-into-entries.md), which says what is different for you.
- **You cannot arrange its code by concept**, as in a project that you share at work: [take the words
  alone](take-the-words-alone.md).

Who does what:

```mermaid
sequenceDiagram
  actor You
  participant Agent
  participant Readers as Four other agents
  participant T as Your terminal
  You->>Agent: five to ten words, from memory
  Agent->>Agent: reads the documentation and the code
  Agent->>You: a small table of concepts
  loop seven cases at most
    Agent->>You: one case, two endings
    You->>Agent: what should happen
  end
  Agent->>Readers: each entry, and nothing else
  Readers->>Agent: what they understood
  You->>T: four-loops accept
  T->>You: each entry, for your yes or no
```

The example is a small program in Python, `groceries`, which does the shopping of a household. Agents wrote most of it, and nobody has said
yet what its ideas are.

<!-- The conversation below was written from the skill `concept-design`, not recorded from a session.
The question was asked and checked with the commands shown, and their output is real; the dialog and the notice are laid out as
docs/reference/questions.md says. -->

## Before you begin

Give the project what four-loops needs, from its root. If it has a `four-loops.toml`, this is done: go on to the sitting.
The command replaces none of your files:

```console
$ four-loops init python
created: .claude/agents/careful-reader.md
created: .claude/agents/cold-reader.md
created: .claude/agents/question-reader.md
created: .claude/settings.json
...
completed: AGENTS.md
...
created: four-loops.toml
...
Next, once that is committed, start a new session of Claude Code here, since one that runs already has no hook, and ask for the skill concept-design: it leads you to the project's own concepts.
```

For a project in Rust it is `four-loops init rust`, and in Clojure `four-loops init clojure`. Among [what it gives](../reference/template.md) are the settings, which
say where the concepts are to live, and the two skills of this sitting: `concept-design`, which leads it, and
`cold-reader`, which reads its outcome. Add them to git with the line that `init` prints, then commit.

In a project that has code, `init` also says which folders it chose for the concepts. If your project has rules of its own on
where code goes, settle that first: [In a project cut into layers](in-a-project-cut-into-layers.md) shows how.

## Start the sitting

Start Claude Code at the project's root and type `/concept-design`. The agent first looks whether the
project states its ideas somewhere. If it does not, the agent reads no further, and asks:

> Before I look any further: which five to ten words name what this project does for somebody? One
> line for each, the word and what it is for. If you would rather see mine first, say so.

## Answer from memory

Write what comes to mind, without opening the code. What you leave out, and what you hesitate over,
is as useful to the agent as the rest:

> - basket: what I am about to buy
> - pantry: what is at home, so that I do not buy it twice
> - checkout: where I pay, and where things go wrong
> - shopping: all of it

It asks before it reads so that you hear your own words first, and not those that the code has
drifted to.

## Look at the table

Ask one thing of each line of the table with which the agent comes back, once it has read the documentation and the names in the
code: would you miss this, if the program stopped doing it?

| Concept | Purpose | Folder | What it gathers |
|---|---|---|---|
| Basket | hold what somebody is about to buy, so that they pay for what they see | `src/groceries/basket/` | `Cart` and `CartManager` of `cart.py`, `TrolleyV2` of `offers.py`, `ShoppingBagDTO` of `api.py` |
| Order | settle once what somebody buys and what they paid for it | `src/groceries/order/` | `Checkout` of `checkout.py`, `PurchaseStatus` of `api.py` |
| Pantry | know what is at home, so that nothing is bought twice or forgotten | `src/groceries/pantry/` | `stock.py`, `InventoryService` of `api.py` |

- **If you would not miss it, it is no concept.** Say so.
- **If you cannot say what a line means in your own words, say that too**: the agent has to find better ones.

Under the table, the agent says where it departed from you:

> You said *checkout*. The code uses it for a page on the screen, so I propose *order* for what is placed
> and paid. *Shopping* has no entry of its own: nothing is done with it but filling a basket and paying
> for it, and both entries speak of that.

<details><summary>A test of yours lists or measures the sources</summary>

The agent writes its proposals in the folders of the table, among your sources, and then runs the project's own checks.
Such a test may refuse files that are no code. The agent then has it pass over these files by name, over nothing else, and tells
you.

</details>

## Judge one case at a time

Pick the ending that you mean. The agent does not ask what you think of the entries. It asks about the cases that they leave open,
one at a time, seven at most, in Claude's own dialog of choices:

```text
Ada puts a carton of milk in her basket. Last week she bought two cartons of milk and a loaf. She presses the button that buys last week's shopping again, then looks at her basket. You choose what becomes of what was there.

What then? If neither, type: neither, then what is.

  Not now
    Nothing changes.
  Three cartons and the loaf: last week's items join those that are there.
    Nothing that she chose is lost, but she may have to take a carton out.
  Two cartons and the loaf: last week's items take the place of those that are there.
    She has last week's shopping and no more, but the carton that she had chosen is gone.
```

Here you mean that nothing which somebody chose may vanish. Your answer is kept, and only then do you read what the agent would have
recommended:

```text
four-loops: Your answer is kept: Three cartons and the loaf: last week's items join those that are there.
The recommendation was: Three cartons and the loaf: last week's items join those that are there.
Its reason: One carton too many is seen and taken out; one that vanished is noticed at breakfast.
To change your answer, say so.
```

The agent then writes the sentence into the proposal and puts the next case. Other replies serve as well:

- **In your own words**, as you would to a colleague: "Add them, I can take one out." The agent records it for you, with
  your words ([answer a question](answer-a-question.md)).
- **"Neither", with what should happen instead.** It often shows the idea that was missing.
- **"I do not understand."** The agent goes back for a smaller case.
- **"Enough for today."** What is settled is in the proposals, and another `/concept-design` goes on from there.

## Finish at a terminal

Read the agent's last message: it says what your answers changed, which sentences are its own and not yours, and what only you can
do. Before it, the agent has had each entry read by four others who see nothing else, the skill `cold-reader`. Two say what
they took it to mean, and two look for sentences that cannot all be true. It has mended what the code or your own words
settle, and asked you the rest.

What only you can do is the command or commands of the last line of the check, in their order:

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.als, src/groceries/basket/CONCEPT.proposed.md
awaiting the owner: acceptance: Order has a proposal: src/groceries/order/CONCEPT.proposed.als, src/groceries/order/CONCEPT.proposed.md
awaiting the owner: acceptance: Pantry has a proposal: src/groceries/pantry/CONCEPT.proposed.md
...
passed; 3 await the owner: `cd '/home/me/groceries' && four-loops accept`
```

While a question about one of these entries is open, the line gives the command that answers it before this one: your
[answer](answer-a-question.md) may still change the text.

Run it yourself. It shows you one concept after another, and asks for `yes` or `no` after each:

- **Judge the entry**, which comes last, whole, in plain words. Your `yes` says that its sentences are what
  you mean. Read those that the agent called its own with the most care: nobody asked you about them.
- **You need not read the claims that may stand above it.** They are in Alloy, a language made for a program, and each stands under the
  sentence of the entry that it restates. A line above them says whether they hold. If it says that one does not, type nothing, and
  ask the agent for the case.

Then run the `git` line that the command prints at its end, so that your yes is kept.

## Next

- **In a project that has code**, the code now moves under its concepts, [one at a
  time](bring-existing-code-under-its-concepts.md).
- **In a new one**, ask for the first piece of work: the agent finds your words in `AGENTS.md`.
- **When an idea changes later**, [change what the concept means](change-what-a-concept-means.md), or start `/concept-design` again
  for that concept alone.
