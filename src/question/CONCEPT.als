-- Question: the sentences of CONCEPT.md, each stated to be broken.

-- One small case with its two endings, and the recommendation held back.
sig Question {}
-- What the owner may answer: one ending, the other, or neither.
abstract sig Answer {}
one sig First, Second, Neither extends Answer {}
-- Whoever acts: the owner, or anybody else, such as an agent.
sig Person {}
one sig Owner extends Person {}

-- One moment: the questions asked; the owner's answers; the questions whose recommendation the owner has seen.
sig State {
  asked: set Question,
  answers: Question -> lone Answer,
  seen: set Question
}

-- The questions that wait for the owner.
fun waiting[s: State]: set Question { s.asked - s.answers.Answer }

-- ask: anyone's.
pred ask[pre, post: State, q: Question] {
  post.asked = pre.asked + q
  post.answers = pre.answers
  post.seen = pre.seen
}
-- answer: the owner's, who then sees the recommendation, and may answer again. An agent may record what they said in
-- conversation: that is the owner's answer here, since who types it is left out. Nothing here would notice an agent that
-- records what the owner never said.
pred answer[pre, post: State, who: Person, q: Question, a: Answer] {
  who = Owner and q in pre.asked
  post.asked = pre.asked
  post.answers = pre.answers ++ q -> a
  post.seen = pre.seen + q
}
-- The owner says not yet of a question that waits: nothing is shown to them.
pred not_yet[pre, post: State, who: Person, q: Question] {
  who = Owner and q in waiting[pre]
  post.asked = pre.asked
  post.answers = pre.answers
  post.seen = pre.seen
}
-- withdraw: anyone's, until it is answered; then the owner's alone. The question goes with all that was kept of it, its
-- answer too, as the program does: the entry does not say what becomes of the answer.
pred withdraw[pre, post: State, who: Person, q: Question] {
  q in pre.answers.Answer implies who = Owner
  post.asked = pre.asked - q
  post.answers = pre.answers - q -> Answer
  post.seen = pre.seen - q
}
-- Any action, by whoever acts.
pred step[pre, post: State, who: Person] {
  (some q: Question | ask[pre, post, q]) or
  (some q: Question, a: Answer | answer[pre, post, who, q, a]) or
  (some q: Question | not_yet[pre, post, who, q]) or
  (some q: Question | withdraw[pre, post, who, q])
}

-- "the recommendation shown only after"
-- At every moment, the owner has answered each question whose recommendation they have seen.
assert ShownOnlyAfter {
  all pre, post: State, who: Person |
    pre.seen in pre.answers.Answer and step[pre, post, who] implies post.seen in post.answers.Answer
}
check ShownOnlyAfter for 4

-- "the owner answers, and the answer is kept"
assert AnswerIsKept {
  all a, b, c: State, other: Person - Owner, q: Question, said: Answer |
    answer[a, b, Owner, q, said] and step[b, c, other] implies c.answers[q] = said
}
check AnswerIsKept for 4

-- "Bring the owner a decision"
-- A question waits for the owner until they answer it, or it is withdrawn. To say not yet is no answer.
assert ItWaitsForThem {
  all pre, post: State, q: waiting[pre] {
    not_yet[pre, post, Owner, q] implies q in waiting[post]
    all who: Person | withdraw[pre, post, who, q] implies q not in waiting[post]
    all other: Question - q, who: Person |
      (ask[pre, post, other] or withdraw[pre, post, who, other] or some a: Answer | answer[pre, post, Owner, other, a])
        implies q in waiting[post]
  }
}
check ItWaitsForThem for 4

-- "withdraw: anyone's, until it is answered; then the owner's alone"
-- Nobody else makes an answered question go, by whatever action; one that waits goes for anybody as for the owner.
assert WithdrawnByWhom {
  all pre, post: State, other: Person - Owner, q: pre.asked {
    q in pre.answers.Answer and step[pre, post, other] implies q in post.asked
    q in waiting[pre] and withdraw[pre, post, Owner, q] implies withdraw[pre, post, other, q]
  }
}
check WithdrawnByWhom for 4

-- "a question is asked as one small case with two endings, "neither" and "not yet" allowed, the recommendation
-- shown only after; the owner answers, and the answer is kept"
run Story {
  some disj a, b, c, d: State, q: Question |
    ask[a, b, q] and not_yet[b, c, Owner, q] and q in waiting[c] - c.seen and
    answer[c, d, Owner, q, Neither] and q in d.seen - waiting[d]
} for 4
