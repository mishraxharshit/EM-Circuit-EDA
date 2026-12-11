# Security Policy

EM-Circuit-EDA is an early-stage research project maintained by individuals. We take security
reports seriously and handle them on a best-effort basis.

## Supported versions

| Version | Supported |
|---|---|
| `main` branch (latest) | Yes |
| Tagged releases `0.0.x` | Only the latest tag |
| Anything older | No |

The project is pre-1.0. There are no long-term-support releases.

## Reporting a vulnerability

**Please do not open a public issue, pull request or discussion for a security problem.**

1. Use GitHub **private vulnerability reporting**: open the repository, go to the
   **Security** tab, and choose **Report a vulnerability**.
2. If that option is not available, email the maintainer at the address listed in
   [CITATION.cff](CITATION.cff).

Please include:

- what the problem is and which part of the project it affects (file, crate, tool or workflow);
- the version or commit hash;
- steps to reproduce, with a small example input if possible;
- what an attacker could do with it, in your own words;
- your name or handle if you want to be credited.

## What to expect

These are targets for a small volunteer project, not guarantees.

| Step | Target |
|---|---|
| Acknowledge your report | within 7 days |
| First assessment (accepted, need more information, or out of scope) | within 14 days |
| Fix or mitigation for a confirmed issue | as soon as practical, depending on severity |
| Public disclosure | after a fix is released, agreed with you |

We follow coordinated disclosure: we ask you to keep the details private until a fix is
available. We will credit you in the release notes and in [CHANGELOG.md](CHANGELOG.md) unless
you prefer to stay anonymous.

## Scope

**In scope**

- `tools/netlist-lab`: the local web page that runs ngspice. It accepts netlist text, so
  bypassing its directive allowlist, reading or writing files, running commands, or reaching
  the server from another web page or another machine is a security issue.
- `ecsim` and the engine crate: crashes, memory-safety problems or unbounded resource use
  triggered by crafted input files or arguments.
- `fdtd` and `wavesim`: memory-safety problems or shader issues reachable from untrusted input.
- Build and release automation: `.github/workflows/`, supply-chain risks, leaked secrets.
- Dependencies pinned in `src/rust/Cargo.lock`, `src/python/uv.lock` and
  `site/package-lock.json`, when the vulnerable code path is actually used by this project.

**Out of scope**

- Wrong numerical results, inaccurate physics or failing gradients. These are normal bugs:
  open a public issue using the bug-report template.
- Running `tools/netlist-lab` exposed to a network or shared with untrusted users. It is a
  local, single-user tool that listens on `127.0.0.1` only (see its README); exposing it is
  unsupported.
- Vulnerabilities in third-party software (ngspice, Rust, Python, Node.js, GPU drivers)
  without a demonstrated impact on this project. Please report those upstream.
- Denial of service against a tool the reporter runs on their own machine with their own input.
- Findings from automated scanners without a working proof of concept.

## Safe harbour

If you act in good faith, stay within the scope above, do not access or change other people's
data, and give us reasonable time to fix the problem before disclosing it, we will not
pursue action against you for your research.

## For contributors

- Never commit secrets, tokens, passwords or private keys. `.env` files are git-ignored; keep
  them that way.
- Do not paste code or data whose licence you do not know. See [CONTRIBUTING.md](CONTRIBUTING.md).
- Keep lock files (`Cargo.lock`, `uv.lock`, `package-lock.json`) committed, so builds are
  reproducible and dependency changes are reviewable.
- Pin GitHub Actions to a version and review workflow changes carefully; workflows have
  access to repository permissions.
- Anything that parses untrusted text (netlists, scene files, CLI arguments) needs a test with
  malformed input.

## Maintainer checklist (GitHub settings)

- [ ] Settings, Code security: enable **Private vulnerability reporting**.
- [ ] Settings, Code security: enable **Dependency graph**, **Dependabot alerts** and
      **Dependabot security updates**.
- [ ] Settings, Branches: protect `main` (require pull request and passing CI).
- [ ] Replace the placeholder contact in [CITATION.cff](CITATION.cff) with a real address.
