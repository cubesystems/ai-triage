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

Reachability comes first: a package that nothing in production runs, loads or links is not
exposed, whatever its advisory says and even when the advisory cannot be read.

Every other finding is judged from its advisory text, not its title. Claude reads it from the scanner's
machine-readable report when one is in the project directory (such as `grype-report.json`), and
otherwise fetches the advisory record through the API's web fetch tool. The tool opens only URLs
already in the conversation: the OSV records ai-triage lists for the CVE and GHSA IDs in the
scanner output, links in the output, the project files or fetched pages. It fetches only from
`osv.dev`, `github.com` and `nvd.nist.gov`, at most 20 pages per run.
The fetching runs on Anthropic's side, so the CI job needs no extra network access.

```sh
ai-triage [--instructions <file>] <scanner output>
```

Run it from the scanned project directory; the tools can read nothing outside it. It prints
the token use, its estimated cost and one verdict per finding, then exits 0 when no finding
is exposed and 1 otherwise. Causes of the failure that are not advisories, such as a pending
reboot, get a verdict line too: exposed when production still runs vulnerable code or the scan
could not check everything. A verdict that names nothing counts as exposed and says so. A missing key, an API error, an unparseable answer or 30 tool
rounds without a verdict also exit 1.

Findings without a known vulnerability (yanked, unmaintained, deprecated) are not exposed.
Code that only runs during install, build, tests or local development is not exposed. A
finding whose exposure the project files cannot rule out is exposed.

## Project notes

`.ai-triage.md` in the scanned directory, when present, is added to the prompt: facts that are
hard to find in the files, such as which binaries ship or which protocol options the app
allows. Claude checks them against the files. `--instructions <file>` reads another file
instead.

## Environment

`AI_TRIAGE_ANTHROPIC_API_KEY`: a Claude Console key. Store it as a protected, masked CI variable.

`AI_TRIAGE_MODEL`: optional model ID, `claude-haiku-5-5` when unset. The cost estimate is
printed only for the default model.

## CI

Download a pinned release, check it against a hash kept in your own repository, and run the
triage only when the scanner fails (GitLab CI shown):

```yaml
frontend audit:
  image: node:24-alpine
  variables:
    AI_TRIAGE_URL: https://github.com/cubesystems/ai-triage/releases/download/v0.4.0/ai-triage-linux-amd64
    AI_TRIAGE_SHA256: 37dd0e102f4d7f5bd47db373fe618a648a9af9adbd67bd85206002b6c2b0cc19
  before_script:
    - wget -q -O /usr/local/bin/ai-triage "$AI_TRIAGE_URL"
    - echo "$AI_TRIAGE_SHA256  /usr/local/bin/ai-triage" | sha256sum -c -
    - chmod +x /usr/local/bin/ai-triage
  script:
    - cd frontend
    - npx --yes audit-ci@7.1.0 --config audit-ci.jsonc > audit.txt 2>&1 || ai-triage audit.txt
```

When a repository builds several images, name the scanned one in the scanner output, so the
triage reads the right Dockerfile:

```yaml
    - echo "The scanned image is the final stage of frontend/Dockerfile." > grype.txt
    - grype "$IMAGE" --fail-on high --output table --output json=grype-report.json >> grype.txt 2>&1 || ai-triage grype.txt
```

The pinned hash makes the job fail if the release file ever changes. Take it from the
release's `.sha256` file once, and update the URL and hash together. On arm runners use
`ai-triage-linux-arm64` and its hash.

The binaries are static, so the same lines work in any Linux image. Alpine images have `wget`
but not `curl`; elsewhere `curl -fsSL -o` works the same.

## Release

Pushing a `v*` tag creates the GitHub release and attaches `ai-triage-linux-amd64` and
`ai-triage-linux-arm64`, each with a `.sha256` file.
