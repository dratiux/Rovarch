# Rovarch CORE

Rovarch CORE is the compatibility layer that runs Roblox for Rovarch, based
on [Rosemary](https://github.com/microlift/rosemary) (GPL-3.0). It lives here as
a separate Rust workspace so its many dependencies stay out of the launcher's
own build.

The launcher downloads prebuilt cores when it needs one; the sources are only
needed when you change the core itself:

```
nix build .#rosemary-steam-tool-archive
cargo test --release
```

See [`AGENTS.md`](AGENTS.md) for the full build and test reference.
