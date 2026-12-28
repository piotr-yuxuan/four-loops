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

## The translations

The pages are in English first. `README.<language>.md` and `docs/<language>/`, with the same folders and file names, hold them in French
(`fr`), in Traditional Chinese as Taiwan writes it (`zh-TW`) and in Simplified Chinese (`zh-CN`).

- A change to an English page need not wait for its translations: the last line of each names the text that it translates, and once that
  has changed, `make book` names the translation, and the book tells its reader. Catch them up before a release: note what `git hash-object
  <English page>` prints, translate what the command that `make book` prints shows, then write what you noted in the last line.
- Nor need a new page: in the book, the English one stands for a translation that is not there yet, and `make book` names it. A translated
  page then links to the English one, `../../how-to/<page>.md`, and to none of its sections. A page that is moved or removed is so in each
  language at once.
- Read `vocabulary.csv` first. It gives one translation for each term, with what it means and where a translator stumbles; add there a term
  that you had to settle. Never vary a term for elegance.
- `<language>/lexicon.md`, a page that English does without, tells the reader what the terms of four-loops mean. The first time that one of
  them stands in the text of a page, a link follows it: `<sup>[📚](../lexicon.md#guichet "hook")</sup>`, whose title is the English term.
- Translate the thought, with nothing added, left out or bent, then write it as somebody who thinks in the language would. French: the
  classical French of a cultured writer of the sixties, *vous*, the subject after the verb in a question, a no-break space before `:` and
  within « », a narrow one before `;`, `!` and `?`. Chinese: a lettered essayist's, 雅而不酸, 您 where a pronoun is needed. Now and then a deadpan
  touch, never in a step that the reader follows, nor one that changes a claim.
- Leave as they are code, commands, what the tool prints and the names of the concepts. Translate the labels of a Mermaid drawing.
- In French, a heading that a link names has no `:`, `;`, `!`, `?` nor « »: GitHub and the book would each make another anchor of their
  no-break space.
- In Chinese, close bold before the punctuation, `**词义**。`: GitHub shows the asterisks otherwise. Write each paragraph on one line.
- A diagram takes its words from `diagrams/words/<language>.toml`: run `python3 docs/diagrams/build.py` after a change there.
  `social-media-preview.html` holds those of the picture of the README, and
  `book/<language>.sed` those of the book itself.
