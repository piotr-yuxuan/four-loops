# Claim

## Purpose

Find where a definition is at odds with itself before code is built on it.

## Operational principle

After the owner states a sentence of an entry as a claim in the concept's `.als`, the solver tries to
break it, up to a scope; a claim that breaks yields a counterexample, which is then asked as a question; a
claim is kept, whether it holds or breaks, until its sentence changes.

## State

- For each item: its claims.
- For each claim: the solver's verdict on its item as it stands, with its counterexample.
- The derived checks: consistent, not vacuous, distinct, independent.

## Actions

- state.
- check.

## Words to use

- claim
- counterexample
- scope

## Words to avoid

- rule: a claim is to be broken, not obeyed
- specification: say claims, since it is retired

## What it is not

A test of code, nor a model in time.

## Done here and nowhere else

Running Alloy.

## Generic over

Items that have claims.
