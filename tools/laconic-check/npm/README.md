# laconic-check

`laconic-check` lints Markdown prose against an Australian house style: spelling, punctuation, numbers and stock phrases. It also checks that an edit kept the original's numbers, code, URLs and negation.

```sh
npx @yungsnat/laconic-check lint README.md
npx @yungsnat/laconic-check preserve before.md after.md
```

This package holds no binary. On first use it downloads the release archive for your platform from GitHub, checks it against the SHA-256 digest pinned in the package before unpacking it, and keeps the binary in your user cache. Later runs check the cached binary against its own pinned digest and use no network unless it differs, when it is downloaded again. Set `LACONIC_CHECK_CACHE_DIR` to choose another folder.

The exit status is the checker's own. If the package cannot install or start the checker, it exits 2, never 1, which means findings.

It needs Node.js 22 or later on Linux (x86_64), Windows (x86_64) or macOS (Apple silicon).

The [checker guide](https://github.com/yungSNAT/Laconic/blob/main/docs/checker.md) covers every command and option, and the [rule reference](https://github.com/yungSNAT/Laconic/blob/main/docs/rules.md) lists the rules.

Licensed under Apache-2.0.
