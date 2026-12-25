# Code signing policy

**Status:** AClicker is applying to the SignPath Foundation programme. Current releases are **not signed yet**. Each one is
published with its SHA-256 so that the download can be checked.

Once the application is approved, the following applies to signed releases:

> Free code signing provided by [SignPath.io](https://about.signpath.io), certificate by
> [SignPath Foundation](https://signpath.org).

## Team roles

AClicker is maintained by one person.

- Committers and reviewers: [alexcorrea2001-Lemon](https://github.com/alexcorrea2001-Lemon)
- Approvers: [alexcorrea2001-Lemon](https://github.com/alexcorrea2001-Lemon)

Changes proposed by anyone else are reviewed before they are merged. Every signing request is approved by hand.

## What is signed and how it is built

- Only `AClicker.exe`, built from this repository.
- Builds run on GitHub Actions, from the workflow in [`.github/workflows/release.yml`](../.github/workflows/release.yml).
  Binaries built on a personal computer are never signed or published.
- The product name is `AClicker`, and the product version matches `Cargo.toml` and the release tag.

## Privacy

See the [privacy policy](PRIVACY.md).

## Reporting a problem

Open an [issue](https://github.com/alexcorrea2001-Lemon/AClicker/issues). Misuse of a signature can also be reported to
support@signpath.io.
