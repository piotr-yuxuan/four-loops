# Tie domains together

This guide states a fact that joins two domains, such as "every fine is of a loan of the
catalogue's books", where neither domain may use the other's concepts. The fact goes in a file
of ties, in the store above both, and is checked with both domains assembled, never with the
root alone.

You need two domains with stores of their own ([add a domain](add-a-domain.md)), an open
store and a ruling, proposed or accepted.

## Write the file of ties

The file stands in the nearest store above both domains, here the root's, since
`src/lending` and `src/catalogue` meet there. Each fact and assertion in it names the domains
that it ties, folders relative to the file's store:

```alloy
--@ four-loops/domains: src/lending, src/catalogue
fact FinedBooksAreCatalogued { Fine.loan.book in Catalogued }

--@ four-loops/domains: src/lending, src/catalogue
assert NoFineWithoutTitle { all f: Fine | some f.loan.book.title }
check NoFineWithoutTitle for 4
```

```console
$ four-loops write .concepts/lending-catalogue.als --decision L8 < lending-catalogue.als
adopted lending-catalogue.als
```

- Every fact and assertion in the file names the same domains: a file of ties holds one set.
- `--@ four-loops/domains` stands above a fact or an assertion only.
- A file of ties declares no concept: a signature or a function that it needs is marked
  `--@ four-loops/aux`.
- In another store than the nearest common one, `check` advises moving the file there.

## Check

```console
$ four-loops check
...
alloy: the root: 9 of 9 checks passed in 120 ms, minisat with the jar's natives, Alloy 6.2.0..., Java 21..., cached
...
alloy: src/catalogue: 11 of 11 checks passed in 260 ms, minisat with the jar's natives, Alloy 6.2.0..., Java 21..., ran
...
alloy: src/lending: 15 of 15 checks passed in 330 ms, minisat with the jar's natives, Alloy 6.2.0..., Java 21..., ran
...
```

The file of ties is in the assembly of each domain that it names, with the other domain's
files and its stores, and in none other: not the root's, which holds neither domain, and not
that of a third domain tied to one of them by another file. A failure that the assemblies
share prints once, with their names.

## When the two declare one name

A tie assembles its domains into one module, so two domains that it joins cannot both declare
`Title`. `check` then reports Alloy's error, followed by the file of ties that joined them and
the remedy: rename one of the two, or move the shared declaration to the store above both,
where both domains read it. Domains that no tie joins may declare one name freely.
