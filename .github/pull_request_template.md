<!-- Do not open a pull request for a security vulnerability. Report it privately, as SECURITY.md describes. -->

## Summary

<!-- What the change does and why. For RDF behaviour, cite the section of the standard that requires it. Link the issue it resolves, for example "Closes #12". A new public item, a new dependency or a breaking change needs an agreed issue first. -->

## Checklist

- [ ] The commit messages follow Conventional Commits, in lowercase, with `!` on a breaking change.
- [ ] Every check in CONTRIBUTING.md passes with no warnings.
- [ ] New behaviour has tests, with the standard's own examples where it gives them.
- [ ] A change to the public API updates every caller, test and doc example in this pull request.
- [ ] The published crates still build without `std`.
- [ ] A change meant to make something faster shows the benchmark before and after it.
