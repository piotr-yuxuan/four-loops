---
name: cold-reader
description: Gives an entry (CONCEPT.md or its proposal) to two fresh readers who see nothing else, and tells what a stranger finds odd in it or takes in two ways. Use after a CONCEPT.proposed.md is written or changed and before the owner is asked to accept it, or when the owner asks how an entry reads to somebody who does not know the project.
---

# Cold reader

Find what an entry says to somebody who has only the entry. You cannot judge that yourself: you know what
it was meant to say.

1. **Take each entry that is new or changed**: the one that the owner names; else every
   `CONCEPT.proposed.md`; else those that `four-loops check` says await the owner.

2. **Write two cases near its edge**, two or three sentences each, with names, in the terms of this
   project's domain. One you believe the concept takes in, the other not; choose them so close to the edge
   that a quick reader could be wrong. End each with a question to answer by yes or no, such as "Is this a
   run?". Note for yourself the answer that the entry is meant to give, and tell it to nobody.

3. **Start two agents `cold-reader` at once, with the same message**: the entry's whole text, then the two
   cases. Nothing more: no path, no name of the project, no other entry, no reason, no word of a second
   reader. Wait for both answers.

4. **Compare the two answers**, heading by heading:

   | The two readers | Then |
   |---|---|
   | took it the same way, as it was meant | leave the sentence alone, even if you would word it better |
   | took it the same way, not as it was meant | the entry says something else: mend its sentence |
   | parted: another purpose, another story, another answer to a case | the entry can be read in two ways |
   | both found the same thing odd, missing or `open` | the entry is odd there, whatever you know |
   | one alone found something odd | drop it, unless the entry's own sentences contradict each other |

5. **Settle what you may, ask the rest.** Where the owner's own words already decide it, write the sentence
   that says so in `CONCEPT.proposed.md`, and change the claim that quotes the old one. Where they do not, it
   is a question to the owner: the case on which the readers parted, told as a story, with their two answers
   as its endings, `from = "cold reader"`. Step 6 of [concept-design](../concept-design/SKILL.md) gives the
   form of a question and how to put it. Ask nothing that would change neither the entry nor the code.

6. **Tell the owner**, for each entry, in a few lines: what both readers took it to be for, the sentences that
   you changed, before and after, and the questions. An entry whose meaning you changed is read again, once,
   by two new readers.
