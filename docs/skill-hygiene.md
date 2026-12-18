# Skill Hygiene & Duplication Audit

On 2026-12-18, all 43 redundant Azure skill copies across `skills-azure/` (22 directories, 981
files, ~6.4 MB) and `skills-archive/` (21 directories, 729 files, ~4.7 MB) were removed,
reclaiming ~11 MB on disk and eliminating 3-way drift. `skills/` is now the single canonical source
for all 70 active skills (including all 28 skills in
[`.copilot-for-azure-skills-manifest.json`](../.copilot-for-azure-skills-manifest.json)).

## Current Inventory (Post-Cleanup, 2026-12-18)

| Directory | Skill Count | Size | Overlap with `skills/` | Status |
| --- | ---: | ---: | ---: | --- |
| `skills/` | 70 | 13M | — (canonical) | Single canonical source |
| `skills-azure/` | 0 | 4.0K | 0 | 22 redundant copies removed on 2026-12-18 |
| `skills-archive/` | 0 | 4.0K | 0 | 21 redundant copies removed on 2026-12-18 |

## Automated CI Gate (`.github/scripts/check-skills.rs`)

`.github/workflows/docs.yml` runs `.github/scripts/check-skills.rs` on every push and PR:

1. **Frontmatter validation**: verifies every `skills/<name>/SKILL.md` exists, has valid YAML
   frontmatter, matches `name: <name>`, and provides a non-empty `description`.
2. **Relative link validation**: verifies relative Markdown links outside fenced code blocks and
   inline code spans resolve to existing files.
3. **Strict overlap gate (`--strict-dups`)**: enforces 0 overlapping skill directories across
   `skills/`, `skills-azure/`, and `skills-archive/` (tightened from `--max-overlap 22` on
   2026-12-18).

## Completed Cleanup (2026-12-18)

1. Confirmed `skills/` as the single authoritative source for all 70 active skills (including all
   28 manifest skills).
2. Removed all 22 redundant copies from `skills-azure/` and all 21 redundant copies from
   `skills-archive/` (43 directories, 1,710 files, ~11 MB reclaimed), retaining only each
   directory's `README.md`.
3. Tightened `.github/workflows/docs.yml` from `--max-overlap 22` to `--strict-dups` (0 overlaps
   allowed).
