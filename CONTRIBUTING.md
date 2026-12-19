# Contributing

## Start with the repository contract

Read `README.md`, `docs/CHARTER.md`, the relevant ADRs, and `docs/progress/` before making changes. Work only in paths assigned to your role by `.github/ownership.yml`. Do not change CORE or APP implementation from a PLATFORM task, or vice versa. Coordinate cross-agent work through GitHub Issues labeled `for:core`, `for:app`, or `for:platform`.

## Branches and pull requests

- Do not commit directly to `main`.
- Use a task-scoped branch and one pull request per ledger task. Keep the PR limited to its owned paths and describe the task ID, intent, risks, and test evidence.
- Use Conventional Commits: `type(scope): imperative subject`, with a scope such as `core`, `app`, or `platform`. Add the required `Agent: <CODE>` trailer for agent work.
- Rebase on the current `main` before publishing when the branch workflow permits it. Do not force-push shared branches.
- Keep secrets, signing credentials, build outputs, APKs, and generated binaries out of Git.

## Validation

Run the focused test suite for changed code and relevant repository validators before requesting review. For CI changes, validate workflow YAML and actionlint, and report hosted GitHub Actions results with the exact tested commit SHA. Distinguish passed, skipped, cancelled, and failed jobs; do not infer a result from another SHA.

## License and third-party material

Preserve existing copyright and license notices. Do not change the repository license or add third-party source/artifacts without documented authorization and provenance. Report suspected vulnerabilities privately using the process in `SECURITY.md`.
