# Publier une version

Ce guide est pour qui entretient four-loops. Il publie une version sur GitHub et sur crates.io, d’où [le guide d’installation](install-four-loops.md) fait prendre le programme à chacun. Vous augmentez le numéro de version et vous poussez `main`. Un seul workflow, **CI/CD**, dans `.github/workflows/ci-cd.yml`, fait la publication sur GitHub, et seulement tant que le dépôt est public. Ensuite, vous publiez la crate.

## Augmenter le numéro de version

1. Écrivez la nouvelle version, telle que `0.3.0`, dans `Cargo.toml` et dans le guide d’installation, sous *Voir qu’il fonctionne* (*See that it works*). Un test compare les deux.

2. Faites-la écrire par cargo dans `Cargo.lock`, puis lancez les contrôles<sup>[📚](../lexicon.md#contrôle "check")</sup> :

   ```console
   $ nix develop
   $ cargo update --workspace
   $ make check
   ```

3. Remettez les traductions à jour. `make book` nomme chaque page qui a changé depuis sa traduction, avec la commande qui montre le changement ; jusque-là, le livre en avertit ses lecteurs.

4. Validez le tout et poussez `main`.

Une fois l’exécution terminée, [les publications](https://github.com/piotr-yuxuan/four-loops/releases) montrent la nouvelle version, avec une étiquette (*tag*) du même nom sur le commit que vous avez poussé. Ses notes mènent aux changements survenus depuis la publication précédente.

Une version n’est publiée qu’une fois. Tant que `main` contient une version qui a son étiquette, un push ne publie rien. Une version qui n’en a pas encore, parce qu’un contrôle a échoué par exemple, est publiée par le prochain push qui réussit, quoi que ce push change.

## Publier la crate

Faites-le une fois la publication présente sur GitHub, puisque `cargo binstall` y prend le programme.

1. Prenez un clone propre du dépôt public, à la version publiée, puisque la crate garde l’empreinte du commit dont elle est issue. Le shell apporte Rust ; la construction a aussi besoin du compilateur C de votre machine :

   ```console
   $ git clone --branch 0.3.0 https://github.com/piotr-yuxuan/four-loops four-loops-0.3.0
   $ cd four-loops-0.3.0
   $ nix develop
   ```

2. Identifiez-vous, la première fois, avec un jeton pris dans [votre compte sur crates.io](https://crates.io/settings/tokens) :

   ```console
   $ cargo login
   ```

3. Lisez la liste de ce que contient la crate. Elle a les sources et ce qu’elles embarquent, comme le dit `include` dans `Cargo.toml`, et aucune page de `docs/` :

   ```console
   $ cargo package --list
   ```

4. Publiez-la. Cargo construit d’abord le programme d’après la seule crate :

   ```console
   $ cargo publish --locked
   ```

**Une version mise sur crates.io y reste pour de bon.** `cargo yank --version 0.3.0 four-loops` empêche les nouveaux projets d’en prendre une qui est fautive et ne supprime rien.

## Publier la première version

GitHub ne lance aucune exécution quand un dépôt privé devient public. La première publication attend donc le prochain push sur `main`, ou une exécution que vous lancez à la main :

1. Tant que le dépôt est encore privé, poussez `main` et attendez que l’exécution soit au vert sous Linux et sous macOS. Elle ne publie rien.
2. Rendez le dépôt public.
3. Activez GitHub Pages, une fois pour toutes : ouvrez **Settings**, **Pages** et choisissez **GitHub Actions** pour source. Dès l’exécution suivante, chaque push sur `main` qui réussit met la documentation, sous forme de livre, à l’adresse <https://piotr-yuxuan.github.io/four-loops/>.
4. Ouvrez **Actions**, **CI/CD**, **Run workflow**, sur `main`. Ou bien, dans un terminal :

   ```console
   $ gh workflow run ci-cd.yml --ref main
   ```

5. Une fois la publication présente, [publiez la crate](#publier-la-crate).
6. Suivez le guide d’installation, avec cargo et sans lui, sur une machine sous Linux et sur une autre sous macOS.

## Savoir ce que lance un push

| Tâche | Ce qu’elle fait | Quand |
|---|---|---|
| `check` | `make check` dans `nix develop`, sous Linux et sous macOS | à chaque push sur n’importe quelle branche et pour une pull request venue d’un fork |
| `build` | le programme pour Linux et pour macOS, et la crate, d’après laquelle cargo construit de nouveau le programme ; chaque programme suit ensuite le guide d’installation et contrôle les assertions d’un nouveau projet | de même |
| `book` | la documentation sous forme de livre en quatre langues, par `make book`, qui refuse un lien rompu et une page que le livre n’énumère pas | de même |
| `release` | la publication, avec les deux archives, là où la version n’a pas d’étiquette | sur `main` du dépôt public, une fois que `check` et `build` ont réussi |
| `pages` | le livre sur GitHub Pages | sur `main` du dépôt public, une fois que `check` et `book` ont réussi |

- **Tant que le dépôt est privé, ses exécutions se paient.** GitHub les prend sur l’usage que comprend votre compte. En décembre 2026, [une minute coûte](https://docs.github.com/en/billing/reference/actions-runner-pricing) 0,006 dollar sous Linux et 0,062 sous macOS. Les exécutions d’un dépôt public sont gratuites.
- **Un fork ne publie rien**, non plus qu’une pull request.
- **Un second push sur `main` attend la fin de la première exécution**, afin qu’aucune publication ne soit interrompue.

## Quand une exécution échoue

| Ce que vous voyez | Que faire |
|---|---|
| `check` ou `build` a échoué | Corrigez et poussez de nouveau : rien n’a été publié et la version est encore libre. |
| `check` a échoué sur un test de `tests/claims.rs` et réussissait auparavant | Lancez de nouveau la tâche qui a échoué : certains de ces tests donnent à Alloy une seconde, qu’une machine chargée de GitHub peut dépasser. |
| `release` ou `pages` a échoué parce que GitHub n’a pas répondu | Lancez de nouveau la tâche qui a échoué, dans la page de l’exécution. |
| `book` a échoué | Corrigez le lien ou la liste que la tâche nomme et poussez de nouveau. La publication ne l’attend pas et le livre précédent reste en place. |
| `pages` a échoué et Pages n’est pas activé | Activez-le, puis lancez une nouvelle exécution, l’un et l’autre comme [pour la première version](#publier-la-première-version). |
| `release` dit que la version a déjà son étiquette | Augmentez le numéro de version. Une étiquette garde sa version même une fois la publication supprimée. |
| Le programme publié est fautif | Corrigez-le et publiez une version supérieure. Laissez la fautive en place, marquée comme préversion (*pre-release*), afin que `latest` mène ailleurs, et retirez sa crate (*yank*). |

<!-- translates dd56fbeec9642754414b792534bf11b689dd4e74 -->
