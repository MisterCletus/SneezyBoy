# SneezyBoy
Update of Snezziboy, with the intent of building out a toolkit for recomps.  AI-Assisted, as I'm a hardware modder familiarizing myself with the tools.  Thanks for stopping by!

## Mission

**Build reusable SNES-to-GBA recompilation tools, with an emulation layer only where needed.** SneezyBoy is an incremental Rust evolution of bubble2k's Snezziboy v0.26. Our goal is to translate 65816 code and hardware interactions into efficient native GBA behavior, not to build a universal SNES emulator.

### Guiding principles

1. **Correctness before optimization.** Establish trustworthy reference behavior, validate against the original implementation, then measure improvements.
2. **Recompile wherever possible; emulate where necessary.** Prefer ahead-of-time translation to native ARM code, with small runtime fallbacks for behavior that cannot safely be resolved statically.
3. **Avoid chasing universal SNES compatibility.** Prioritize capabilities that advance real recompilation projects. Perfect emulation is not a prerequisite, and the runtime remains subordinate to the recompiler.

Develop in reproducible, reversible steps; preserve the GBA's native graphics hardware and scarce memory where possible. Use original or freely licensed test programs and keep commercial ROMs and assets out of the repository.

## Development

- [Phase 1 Rust conversion and testing](https://github.com/MisterCletus/SneezyBoy/pull/1) (draft)
- [Technical notes and conversion roadmap](https://github.com/MisterCletus/SneezyBoy/blob/rust/phase-1/docs/phase-1.md)

Phase 1 includes a host builder and independently testable reference components. It is not yet a complete Rust emulator or an AOT recompiler.
