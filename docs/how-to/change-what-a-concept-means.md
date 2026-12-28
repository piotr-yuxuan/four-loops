# Change what a concept means

At the end of this guide an [entry](../reference/entry.md) that you had accepted says something else, with your yes on it, in git.
You need it when an idea of the project has changed. For an idea that has no entry yet, [add a concept](add-a-concept.md); when an
agent asks which of two meanings you want, [answer its question](answer-a-question.md).

An agent proposes the new text, and you accept or decline it at a terminal:

```mermaid
sequenceDiagram
  actor You
  participant Agent
  participant T as Your terminal
  You->>Agent: what should be true, in your own words
  Agent->>You: a proposal waits beside the entry
  Note over You,Agent: until you accept, the entry counts as it was
  You->>T: four-loops accept
  T->>You: the lines that would change
  alt you type yes
    T->>You: the proposal becomes the entry, and a line commits it
  else you type no
    T->>You: the proposal is removed, and the entry stays
  end
```

You may also [edit the entry yourself](#edit-the-entry-yourself-instead), without an agent.

The example is the concept *Basket* of a small program, `groceries`: it holds what you are about to
buy. The shop had no coriander on Wednesday, and your basket has just lost it without a word on the next
order.

## Have the change proposed

Tell the agent what should be true, in your own words:

> An item that the shop has run out of is still something that I want. Leave it in the basket, and let the next order take it.

It writes the whole new text beside the entry, in `src/groceries/basket/CONCEPT.proposed.md`. If the concept has
[claims](../reference/claims.md) and the change touches them, it writes `CONCEPT.proposed.als` too. The entry itself it may not
edit: Claude Code refuses it, by the settings and [the hook](../reference/hook.md) that `four-loops init` gave the project. Then it
runs the check:

```console
$ four-loops check
awaiting the owner: acceptance: Basket has a proposal: src/groceries/basket/CONCEPT.proposed.md
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

The check passes: a proposal counts for nothing yet, and every other agent goes on with the entry as
it was.

## Read what would change

Run the command that the last line gives, in a terminal of your own. It shows the lines that change,
each under its section:

```console
$ cd '/home/me/groceries' && four-loops accept

Basket, in src/groceries/basket/ (1 of 1)

It has no claims.
It stands as you last accepted it.
A proposal waits, CONCEPT.proposed.md: these are the lines that it changes.

---- CONCEPT.md
  ## Operational principle
- pay for. An item that the shop has run out of is taken out, and named.
+ pay for. An item that the shop has run out of is not paid for. It stays in the basket, marked so, and the next order
+ takes it.

`yes` accepts it, `no` declines the proposal, each with words after it if you like. Anything else changes nothing.
>
```

Is this what you meant, and is it all that changes? Those are the two questions. Where the concept has
claims, the command also says whether they hold.

## Accept it, or decline it

**To accept**, type `yes`, with your reason if you like. Your words are kept with the acceptance:

```console
> yes, I do want the coriander
Accepted: Basket.
```

The proposal takes the place of the entry, and the page in `AGENTS.md` is written again if the
concept's line has changed.

**To decline**, type `no`. Say why, and tell the agent too: your reason is kept in [the
journal](find-out-whether-it-helps.md) alone, which it does not read.

```console
> no, say it without speaking of the shop
Declined: the proposal of Basket is removed, and it stands as you last accepted it. Your reason: say it without speaking of the shop
```

Without reading it again, `four-loops decline basket` does the same.

**If you do not know yet**, press Enter. Nothing changes, and the proposal waits.

## Commit it

Copy the line that the command ends with, and run it. No other worktree has your acceptance until it is committed. The line commits
what the command wrote, with the new concepts that the page names, and nothing else that you may have staged:

```console
This line keeps it in git, without which no other worktree has it:

git -C '/home/me/groceries' add -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md' && git -C '/home/me/groceries' commit -m 'Accept Basket' -- '.four-loops/accepted/basket.toml' 'src/groceries/basket/CONCEPT.md'
```

Then ask the agent to bring the code to the new meaning: nothing has changed there yet.

## Edit the entry yourself, instead

Write in `CONCEPT.md` directly, since it is yours. Suppose that you are tired of reading
`CheckoutManager` in the code, and add one line to the words that *Order* avoids:

```markdown
- checkout: say order
```

The check sees that the text is no longer the one that you accepted. It cannot know who changed it, so
it asks:

```console
$ four-loops check
awaiting the owner: acceptance: Order changed since 2026-12-22: src/groceries/order/CONCEPT.md
note: page: AGENTS.md is out of step with an entry that awaits the owner, whose `accept` writes it again. For a new concept, run `four-loops page` now and commit what it writes, so that other agents find it
...
passed; 1 awaits the owner: `cd '/home/me/groceries' && four-loops accept`
```

`four-loops accept order` now shows the whole text, because only the digest of the former one was kept;
`git diff` shows what changed. Type `yes`, and commit with the line that it prints. If you did not make
the edit, press Enter, and put the former text back with git.

## See also

- [Acceptance](../reference/acceptance.md): every case, and what is recorded.
- [Why only you accept a meaning](../why/why-only-you-accept.md).
