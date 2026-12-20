# The words of four-loops

What the documentation means by each of its own words. The first eight are concepts of four-loops
itself, whose entries in [`.concepts/`](../../.concepts) have the last word. `four-loops concepts`,
run in this repository, prints them with the functions that serve them.

| Word | What it means | More |
|---|---|---|
| **store** | The `.concepts/` folders of a project. Only four-loops writes in them. | [The concept store](store.md) |
| **concept** | A meaning that one of the project's words stands for. | [Few concepts](../explanation/concepts-first.md#few-concepts-and-the-rest-said-with-them) |
| **specification** | The project's meanings stated in Alloy, in the store's `.als` files. | [Checks](checks.md) |
| **decision** | A record in the store. Either a *ruling*, which says what was decided, or an *open question*. | [Have a meaning accepted](../how-to/have-a-meaning-accepted.md) |
| **difference** | A record that the code and the specification disagree, and which of them is to change. | [Record a difference](../how-to/record-a-difference.md) |
| **home** | The types, the functions and the files that belong to a concept. | [`code.toml`](store.md#codetoml) |
| **rule** | What the names of the code must respect. A rule *advises*, or *refuses* once the project raises it. | [The hook](hook.md) |
| **baseline** | The violations that were accepted on the day of adoption. It only shrinks. | [Adopt four-loops](../how-to/adopt-in-an-existing-project.md) |

| Word | What it means | More |
|---|---|---|
| **entry** | What a concept means, in English or another language, beside its Alloy. | [Pairs](../explanation/pairs-and-domains.md) |
| **kernel** | The concepts that no other concept can express. | [Few concepts](../explanation/concepts-first.md#few-concepts-and-the-rest-said-with-them) |
| **derived term** | A word defined from the kernel, which adds no fact. | the same |
| **Alloy** | The language in which the specification is written, and the program that looks for worlds that fit it or break it. | [Formal checks](../explanation/formal-checks.md) |
| **signature** | In Alloy, a kind of thing, such as *loan*. Its fields tie it to other things. | [The tutorial](../tutorials/getting-started.md) |
| **owner** | The person who answers for what the project's words mean. | [Who accepts](../explanation/integrity.md#who-accepts) |
| **word to avoid** | A word that a concept's entry rejects, for that concept. | [Find words to avoid](../how-to/find-words-to-avoid.md) |
| **open**, **frozen** | The store's two states: meanings may change, or they stand while code is written. | [Freeze the store](../how-to/freeze-the-store.md) |
| **accept** | What only the owner does: to say, in their own words, that the specification means what they mean. | [Who accepts](../explanation/integrity.md#who-accepts) |
| **adopt** | To have four-loops examine a change made by hand, and record it. | [`adopt`](commands.md) |
| **domain** | A part of the project that has its own store, for words of its own. | [Add a domain](../how-to/add-a-domain.md) |
| **tie** | A fact about two domains, kept in a store above both. | [Tie domains together](../how-to/tie-domains.md) |
| **hook** | The program that Claude Code runs before each edit. | [The hook](hook.md) |
| **sweep** | The same rules applied to the whole tree. | [`sweep`](commands.md) |
| **scope** | How many things of each kind Alloy may put in a world that it looks for. | [Bounded analysis](../explanation/formal-checks.md#bounded-analysis) |
