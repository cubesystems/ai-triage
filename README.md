# ai-triage

## Why

Dependency audits such as `npm audit` and `composer audit`, and image scanners such as Grype,
compare installed package versions with advisory databases. A match says the package has a
known vulnerability, not that the app is affected: usually the vulnerable function is never
called, or the attack needs input the app never accepts. When nearly every failed audit is a
false alarm, people stop looking, and a real one goes unnoticed. ai-triage keeps the scan
failing only for findings an attacker can exploit.

## What it does

Decides whether a failed dependency or image vulnerability scan is a real exposure. Claude
(Haiku 5.5 by default) reads the scanner output, looks through the project with read-only tools, and
judges each failing finding: can an attacker reach its vulnerable code in production?

```sh
ai-triage <scanner output>
```

Run it from the scanned project directory; the tools can read nothing outside it. It prints
the token use, its estimated cost and one verdict per finding, then exits 0 when no finding
is exposed and 1 otherwise. A missing key, an API error, an unparseable answer or 30 tool
rounds without a verdict also exit 1.

Findings without a known vulnerability (yanked, unmaintained, deprecated) are not exposed.
Code that only runs during install, build, tests or local development is not exposed. A
finding whose exposure the project files cannot rule out is exposed.

## Environment

`AI_TRIAGE_ANTHROPIC_API_KEY`: a Claude Console key. Store it as a protected, masked CI variable.

`AI_TRIAGE_MODEL`: optional model ID, `claude-haiku-5-5` when unset. The cost estimate is
printed only for the default model.

## CI

Download a pinned release, check its hash, and run the triage only when the scanner fails
(GitLab CI shown; use `arm64` on arm runners):

```yaml
frontend audit:
  image: node:24-alpine
  variables:
    AI_TRIAGE: https://github.com/cubesystems/ai-triage/releases/download/v0.1.0/ai-triage-linux-amd64
  before_script:
    - wget -q "$AI_TRIAGE"
    - wget -q "$AI_TRIAGE.sha256"
    - sha256sum -c ai-triage-linux-amd64.sha256
    - chmod +x ai-triage-linux-amd64 && mv ai-triage-linux-amd64 /usr/local/bin/ai-triage
  script:
    - cd frontend
    - npx --yes audit-ci@7.1.0 --config audit-ci.jsonc > audit.txt 2>&1 || ai-triage audit.txt
```

The binaries are static, so the same lines work in any Linux image.

## Release

Pushing a `v*` tag creates the GitHub release and attaches `ai-triage-linux-amd64` and
`ai-triage-linux-arm64`, each with a `.sha256` file.
