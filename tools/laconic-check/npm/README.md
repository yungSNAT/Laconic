# laconic-check

`laconic-check` lints Markdown prose against an Australian house style: spelling, punctuation, numbers and stock phrases. It also checks that an edit kept the original's numbers, code, URLs and negation.

```sh
npx @yungsnat/laconic-check lint README.md
npx @yungsnat/laconic-check preserve before.md after.md
```

This package holds no binary. On first use it downloads the release archive for your platform from GitHub, checks it against the SHA-256 digest pinned in the package before unpacking it, and keeps the binary in your user cache. Later runs check the cached binary against its own pinned digest and use no network unless it differs, when it is downloaded again. Set `LACONIC_CHECK_CACHE_DIR` to choose another folder. It must be one that only you can write to, because the binary is checked just before it starts and a change made in between would go unseen.

The [exit status](https://github.com/yungSNAT/Laconic/blob/main/docs/checker.md#exit-status) is the checker's own. If the package cannot install or start the checker, it prints the reason and exits 2, or 1 under `hook`, where 2 would send the agent back to work. The checker uses the same numbers for its own errors, so the status alone does not show which of them failed.

It needs Node.js 22 or later on Linux (x86_64), Windows (x86_64) or macOS (Apple silicon).

The [checker guide](https://github.com/yungSNAT/Laconic/blob/main/docs/checker.md) covers every command and option, and the [rule reference](https://github.com/yungSNAT/Laconic/blob/main/docs/rules.md) lists the rules.

Licensed under Apache-2.0.
