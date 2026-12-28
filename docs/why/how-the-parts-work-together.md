# How the parts work together

**four-loops is eight concepts, and everything begins from the texts that you accepted.** From them comes what an agent meets as it writes code. Into them leads
what happens when a meaning changes. You speak twice in all of it: once to choose, and once to accept.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/eight-parts-dark.svg">
  <img alt="Concept holds the entries that you accepted. From them come what an agent meets as it writes: Page, Advice and Wall. When a meaning changes, Claim finds a case, Question puts it to you, and Acceptance takes your yes, which changes the entries. Journal keeps a line of what happened." src="../diagrams/eight-parts-light.svg">
</picture>

The eighth, **Journal**, keeps a line for each remark, question, broken claim, crossed wall and acceptance, and what came of it, so that you judge from what happened whether
the tool helps.

## The eight, each by its purpose

| Concept | Purpose | What you see of it |
|---|---|---|
| **Concept** | state, in your words, what each idea of a project is for | the *entry*, `CONCEPT.md`, such as `src/groceries/basket/CONCEPT.md` |
| **Page** | give every agent the project's words before it writes | one line for each concept in `AGENTS.md`, and the whole entry when an agent opens a file of its folder with Claude Code's own tools |
| **Wall** | give each concept one place in the code | an error that names an import from one concept's folder into another's, and where the code belongs |
| **Claim** | find where a definition is at odds with itself | sentences of an entry stated in Alloy, in `CONCEPT.als`, and the case that breaks one |
| **Question** | bring you a decision in the form in which you decide best | one small case with two endings; the recommendation after your answer |
| **Acceptance** | keep the meaning yours | whatever differs from the text that you accepted, shown as awaiting you |
| **Advice** | tell an agent what a word means here, as it uses it in a name | a remark that forbids nothing, and one question at the end of its turn |
| **Journal** | let you know whether the tool helps | `four-loops journal`, which you mark right or wrong |

## What ties them

- **Each can be explained without the others.** *Claim* says: this sentence broke, and here is the case. *Question* takes a case and two endings, from
  anybody.
- **Neither calls the other.** Were *Claim* to write questions, nobody could understand or change the one without the other.
- **What joins them is written between them**: *when a claim breaks, a question is asked, with the case that broke it.* four-loops calls this a
  **synchronization**, after [Daniel Jackson](concept-design.md). Each is one file of `src/syncs/`, the only folder that may import every concept.

These are the synchronizations of today:

| When | Then | You meet it in |
|---|---|---|
| An entry is new or changed | *Page* writes its line and its folder's file; *Wall* takes its folder into account | `four-loops page`, and a yes to `four-loops accept` |
| | *Acceptance* shows it as awaiting you | `four-loops check` |
| You are about to accept | *Claim* says whether the claims hold | `four-loops accept` |
| A claim breaks | *Question* takes the case that breaks it | `four-loops question ask`, which `check` tells the agent to run |
| You answer | an agent writes the sentence that you chose in a proposal; where the ending states none, it mends the code or the claims; after `neither`, your own words say what follows | Claude's dialog, through the skill `open-questions`, or `four-loops question answer` |
| An agent edits an entry | the edit is refused, and the agent is told to propose | Claude Code, through the project's settings and [the hook](../reference/hook.md) |
| A subagent starts without the project's instructions | *Page* gives it the page | the same hook |
| An agent adds a name that holds a word of a concept | *Advice* tells it what the word means here | the same hook |
| An agent ends its turn, and such a name still stands | *Advice* asks it, once, to mend the name or to say why it stays | the same hook, and `four-loops keep` |
| A word is asked, a remark is made, a claim breaks, a wall is crossed, a question is put, a text is accepted or declined | *Journal* keeps a line of it | `four-loops journal` |

**A synchronization happens when a command runs or the hook is called**, since nothing stays awake to watch your files. That is why
`four-loops check` stands before each commit: it finds whatever is out of step, whoever put it so.

## One edit of the code, followed

You ask an agent: *Let me buy last week's shopping again.* The program is that of [One idea, one name](one-idea-one-name.md).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-edit-dark.svg">
  <img alt="The page tells the agent, as its session starts, that Basket holds what you are about to buy. The agent imports Order into basket; the check names the import that crosses the wall; the agent writes a synchronization, and the check passes." src="../diagrams/one-edit-light.svg">
</picture>

1. **The agent reads your words first.**
   The page has a line for *Basket*, so the agent knows that what one is about to buy has a name here, and a place:

   ```markdown
   - **Basket** (`src/groceries/basket/`): hold what somebody is about to buy, so that they pay for what they see and for nothing else. Avoid: cart (say basket), trolley (say basket), bag (say basket), product (say item). Done only there: deciding what somebody is about to pay for.
   ```

2. **It crosses a wall.**
   Last week's items are in an order, so it brings that type to where it is working, `from groceries.order import Order`, and the check names the line and three ways out:

   ```console
   error: wall: src/groceries/basket/again.py:3: `groceries.order.Order` crosses the wall between basket and order. A reaction of one to the other belongs in src/groceries/syncs/; a name or a value without meaning, in src/groceries/shared/. A value with a meaning stays where it is, and a synchronization hands it over. Do not copy the type.
   ```

   With that one import, *Basket* could no longer be read, tested or changed without *Order*.

3. **It moves the line to where it belongs.**
   *When an order is bought again, its items join the basket* is a sentence of neither concept, so it gets a file of its own:

   ```python
   # src/groceries/syncs/buying_again.py: when an order is bought again, its items join the basket.
   from groceries.basket import Basket
   from groceries.order import Order


   def buy_again(basket: Basket, last: Order) -> None:
       basket.put(last.items)
   ```

You did nothing, and the screen shows the milk, the eggs and the bread, which are what you pay for.

### And if the agent had written a `CartManager` all the same?

- **Nothing would have failed.** A new type that imports nothing from *Basket* crosses no wall, and no entry has changed.
- **In Claude Code, the agent is told beside the result of its edit:**

  ```text
  `CartManager` (src/groceries/order/again.py): *Basket* avoids *cart* and says *basket*: hold what somebody is about to buy, so that they pay for what they see and for nothing else (src/groceries/basket/). Keep the name only if it means something else here.
  ```

- **It judges, since a program sees the word and not what was meant.** If the name still stands at the end of its turn, it is asked once to mend it or to
  say why it stays, as with `four-loops keep CartManager 'The shop calls its service so.'`
- **Many remarks do not apply**, and then the name stays.

## One change of meaning, followed

You ask: *Let me add milk to an order that I have paid for.* The entry of *Order* knows no such thing.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../diagrams/one-change-of-meaning-dark.svg">
  <img alt="The agent proposes that a paid order may take more items; the check finds that the sentence An order is paid once breaks; the agent puts a story with two endings to you; you answer; the agent writes your sentence in the proposal, and you accept it." src="../diagrams/one-change-of-meaning-light.svg">
</picture>

1. **The agent proposes, and may not edit.**
   Beside the entry it writes the whole text again with one action more, *add (order, item): an order that is paid takes this item too, and waits to be paid again*, and states it in
   Alloy too. Every other agent goes on with the text that you accepted.

2. **A sentence breaks.**
   The entry already says *An order is paid once*, and the solver finds an order that was paid and has no payment any more:

   ```console
   ...
   error: claim: src/groceries/order/CONCEPT.proposed.als:28: PaidOnce breaks: "An order is paid once."
     pre = State$2, post = State$3, o = Order$3
     State$2: placed Order$3; payment ..., Order$3 -> Voucher$0
     State$3: placed Order$3; payment ...
     ...
     four-loops question ask <id> --claim order.PaidOnce
   ```

   The agent could easily have made the error go, by taking the sentence out. What an order *is* has become undecided, and that is for you.

3. **You get the case, told as something that could happen to you:**

   ```text
   You order eggs on Monday evening, and pay 220p. On Tuesday morning you ask for milk to be added to that order,
   and pay for it. On Wednesday you look up what you paid.

   1. The list shows one order, eggs and milk, paid on Tuesday. Nothing says any more that you paid on Monday.
      The entry would then say: "An order that is paid may take more items, and is then paid again."

   2. The list shows two orders: eggs, paid on Monday, and milk, paid on Tuesday.
      The entry would then say: "An order that is paid takes no more items: what comes later is a new order."
   ```

4. **You answer `2`, and only then read what the agent would have recommended.** While a question is open, `check` says that it awaits you, and does not fail.

5. **You accept the text.** `four-loops accept` says that the claims hold, then shows the line that changes:

   ```text
   ---- CONCEPT.md
     ## Operational principle
   + An order that is paid takes no more items: what comes later is a new order.
   ...
   > yes
   Accepted: Order.
   ```

6. **The rest follows from your yes.** The proposal takes the place of the entry, the page is written again, and the command ends with the `git` line that
   keeps all of it, for you to run. The code comes last: a few lines in the synchronization that you have seen.

You typed two lines in all, one to choose and one to accept. [Why only you accept a meaning](why-only-you-accept.md) says why neither was left to an
agent, and [What a claim is worth](what-a-claim-is-worth.md) how far you may trust what the solver said.
