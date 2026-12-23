# SigmaOS-pacman-conf

Pacman configuration management for SigmaOS.

## Features

- **Repository Management**: Add, remove, list repositories
- **SigLevel**: Never, Optional, Required, Package, Database, DatabaseOptional
- **Configuration Options**: Add, remove, list config options
- **Server Mirrors**: Mirror list per repository
- **JSON Persistence**: `$XDG_STATE_HOME/sigmaos/pacman-conf.json`

## CLI

```
sigmaos-pacman-conf add-repo <name> <siglevel>
sigmaos-pacman-conf remove-repo <name>
sigmaos-pacman-conf list-repos
sigmaos-pacman-conf add-option <key> <value> <section>
sigmaos-pacman-conf remove-option <key>
sigmaos-pacman-conf list-options
sigmaos-pacman-conf path
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-pacman](https://github.com/AaryanSinghChauhan09/SigmaOS-pacman) — Universal Pacman wrapper for SigmaOS. Delegates to the system's pacman while tracking installs in the SigmaOS solver DB. Supports install, remove, and search actions. Generates /etc/pacman.d/sigmaos.conf with core/extra mirrors if needed.
- [SigmaOS-reflector](https://github.com/AaryanSinghChauhan09/SigmaOS-reflector) — Mirror reflector service for SigmaOS with latency-based mirror ranking
- [SigmaOS-mirror-sync](https://github.com/AaryanSinghChauhan09/SigmaOS-mirror-sync) — mirror-sync port — pacman mirror selection
