# security and provenance policy

prizeline is pre-release software (`0.1.0-dev`) with no published packages. security fixes land on `main`; there are no maintained release branches yet.

two kinds of problem should be reported **privately** instead of in a public issue: security vulnerabilities, and provenance problems.

## what counts as a vulnerability

- **memory safety in the C ABI.** `prizeline-ffi` is the only crate that allows `unsafe`. undefined behavior reachable by a caller who follows the documented contract (initialized, correctly typed, correctly sized buffers; valid handles) is a vulnerability. so is a crash or out-of-bounds access triggered through a stale or forged handle, which the ABI is meant to reject.
- **panics or unbounded resource use from untrusted input**, such as a decklist string or a caller-supplied schema or vocabulary table.
- **hidden-information leaks.** anything that lets a seat's observation, legal-action mask, or search result depend on cards that seat should not be able to see. for an engine whose purpose is trustworthy training data this is a correctness bug of the highest severity, and it is handled with the same urgency.

ordinary rules bugs (a card that does the wrong thing, a trigger at the wrong time) are not security issues. please file those as public bug reports.

## what counts as a provenance problem

the repository must contain only independently authored material (see [docs/PROVENANCE.md](docs/PROVENANCE.md)). report privately if you believe it contains any of:

- code, schemas, or constants copied or derived from a proprietary game client or from another simulator;
- card text copied word for word, card images, artwork, or logos;
- proprietary binaries, model weights, private file paths, credentials, or personal data;
- a real card name or franchise term in a crate that is meant to be free of them.

private reporting matters here because a public issue that quotes the offending material spreads it further.

## how to report

1. open a public issue titled `private contact request` with **no details**, and the maintainer will arrange a private channel.
2. once private vulnerability reporting is enabled on this repository's **Security** tab, you can also use **Report a vulnerability** directly to open a private advisory visible only to you and the maintainer.

please include:

- the commit you tested (`git rev-parse HEAD`), your OS, and `rustc --version`;
- the smallest reproduction you have: a seed and command line, a test, or a short C or rust caller;
- for a provenance report, the file and lines, and a pointer to the material you believe they came from. **do not attach or paste the third-party material itself.**

## what to expect

this is a one-maintainer project, so responses are best effort and there is no guaranteed turnaround. reports are acknowledged, confirmed issues are fixed on `main` with a regression test, and reporters are credited in the fix unless they ask not to be. confirmed provenance problems are removed first and discussed second.

there is no bug bounty.
