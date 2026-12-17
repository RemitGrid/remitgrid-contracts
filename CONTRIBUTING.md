# Contributing to remitgrid-contracts

1. Pick an open issue and ask to be assigned. One contributor per issue at a time; an issue is unassigned after 48 hours without a draft pull request.
2. Read the issue's "Where the change goes" and "Acceptance criteria". Change only the files it lists.
3. Branch from `main`: `feat/…`, `fix/…`, `docs/…` or `chore/…`, with the issue number, e.g. `feat/12-transfers-of`.
4. Commit with Conventional Commits: `type(scope): description`. One logical change per commit.
5. Run the local checks listed in the README (they arrive with the Cargo workspace in milestone M0).
6. Open a pull request with `Closes #<issue>`, what changed and how you tested it.

The order of work is always: change `SPEC.md` first, then the code, then the tests that prove the spec.

Maintainers reply to every issue comment and pull request within 24 hours.
