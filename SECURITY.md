# Security policy

## Audit status

Invarium has not been audited. It is a testing tool: a passing suite means your contract survived the sequences Invarium tried, not that it is free of bugs. Keep using audits, reviews and your own tests.

The contracts under `examples/` exist only to test Invarium. They are not audited and must not be deployed. The ones under `examples/broken/` are wrong on purpose.

## Supported versions

Invarium is before its first release. Only the latest commit on `main` gets fixes.

## What counts as a security issue

- A bug that makes an invariant pass when the contract under test breaks it (a false negative). Teams rely on a green run, so this is the most serious kind of bug here.
- A way for the contract under test, or crafted input, to stop Invarium from checking invariants without the run failing.
- Anything in this repository that could leak secrets or run unexpected code on a contributor's machine or in CI.

A false positive (an invariant failing on a correct contract) is a normal bug. Please open a regular issue for it.

## Reporting

Please report security issues privately through GitHub: open the repository's **Security** tab and choose **Report a vulnerability**. Don't open a public issue or pull request for them.

Include what you ran, what you expected, what happened, and a minimal contract or action sequence that shows it if you can. We aim to reply within 5 working days and to agree a disclosure date with you once a fix is ready.
