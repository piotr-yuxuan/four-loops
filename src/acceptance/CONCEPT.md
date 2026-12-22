# Acceptance

## Purpose

Keep the meaning the owner's: an item counts as the owner last accepted it, and only the owner accepts.

## Operational principle

After the owner accepts an item at a terminal, any change to it shows as awaiting the owner, without
failing the build, until they accept it again or it is undone; an agent may propose a change, and its
attempt to accept is refused.

## State

- For each item: the digest last accepted, when, and the owner's words if any.
- For each item, the proposal that waits, if any: whoever proposes next goes on from it.

## Actions

- propose: anyone's.
- accept: the owner's, at a terminal.
- decline, a proposal: the owner's, at a terminal.
- verify.

## Words to use

- accept
- proposal
- awaiting

## Words to avoid

- approve: say accept
- ruling: say acceptance
- lock: it is retired
- freeze: it is retired
- open: it is retired

## What it is not

A vote, nor a review of code.

## Done here and nowhere else

Deciding whether an item is as the owner accepted it.

## Generic over

Items; in four-loops, entries and their claims.
