# Writing in `docs/`

These pages are for people who meet four-loops for the first time, or need one thing from it now.

- Put a page where [Diátaxis](https://diataxis.fr/) puts it, and give it that one job:
  - `tutorials/`: a lesson that the reader follows from start to end, and that always works. It asks questions on the
    way, each answer folded beneath it;
  - `how-to/`: the steps to one goal, for a reader who knows the tool a little;
  - `reference/`: what each command, file and variable is, complete and dry;
  - `why/`: why it is so, and what was measured.
- Link a new page in the README's table of every page and list it in `book/_quarto.yml`; take a removed one out of both.
- Put the answer first: the first lines say what the page gives, or what it concludes.
- Draw what a newcomer has to picture. An idea that a page rests on gets a diagram of `diagrams/`: its source is
  `diagrams/src/<name>.svg`, without colors, and `python3 docs/diagrams/build.py` makes the light and the dark version, in the
  colors of the social media preview. Put it in a `<picture>`, its `alt` being the source's `<desc>`. A small choice or an order
  within a guide is Mermaid: nine nodes at most, no colors of our own. Look at each, light and dark.
- Write British English, linearly: each idea where it is first needed, with a worked example.
- Tell every example on one project, `groceries`, an application to buy groceries with: its concepts are *Basket*, *Order*, *Pantry*,
  *Delivery*, *Later* and *Refund*. The names that went wrong in it are those that agents do write: `CartManager`, `TrolleyV2`,
  `CartItemDTO`, `ShoppingBagService`, `TransactionManager`, `PurchaseStatus`. The skills in `.claude/skills/` and what `init`
  gives tell it too. The case studies are real projects, and stay so.
- Speak of the three ways to use four-loops in the README's words and order: words; words and walls; words, walls and
  claims.
- Call a thing by what it is, never by a number, such as a plan's or a decision's.
- State only what the tool does today. `reference/` is the contract that the tests hold it to, so be exact there.
- Lead with what works, in few numbers. Each has its denominator and says which part of four-loops was tried, in
  `why/what-it-brings.md` or a page that it leads to; the README repeats two or three. No prices.
- An accepted page of `decisions/` is a record: never rewrite one, add another.
- In the output that a page shows, `...` stands for what varies or is left out, and a line `> ...` is typed by the
  owner at a terminal.
- `tests/tutorials.rs` runs every command of the three lessons, and compares what they print.
- See the result with `make book`, which refuses a broken link and a page that is not listed.
