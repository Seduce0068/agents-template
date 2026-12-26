# Skill Hygiene & Duplication Audit

On 2026-12-18, all 43 redundant Azure skill copies across `skills-azure/` (22 directories, 981
files, ~6.4 MB) and `skills-archive/` (21 directories, 729 files, ~4.7 MB) were removed,
reclaiming ~11 MB on disk and eliminating 3-way drift.

On 2026-12-21, to reduce always-on skill-catalog token overhead (estimated ~4,783 tokens across
28 frontmatter descriptions, ~45.9% of the previous ~10,428-token catalog) and prevent unrelated
skill misfires, all 28 Azure/Microsoft manifest skills in
[`.copilot-for-azure-skills-manifest.json`](../.copilot-for-azure-skills-manifest.json) were moved
from `skills/` to `skills-archive/` with zero overlap.

## Current Inventory (2026-12-27)

| Directory | Skill Count | Overlap with `skills/` | Status |
| --- | ---: | ---: | --- |
| `skills/` | 46 | — (canonical) | Active skills loaded into always-on catalog |
| `skills-archive/` | 28 | 0 | 28 Azure/Microsoft manifest skills archived on 2026-12-21 |
| `skills-azure/` | 0 | 0 | 22 redundant copies removed on 2026-12-18 |

## Automated CI Gate (`.github/scripts/check-skills.rs`)

`.github/workflows/docs.yml` runs `.github/scripts/check-skills.rs` on every push and PR:

1. **Frontmatter validation**: verifies every `skills/<name>/SKILL.md` exists, has valid YAML
   frontmatter, matches `name: <name>`, and provides a non-empty `description`.
2. **Relative link validation**: verifies relative Markdown links outside fenced code blocks and
   inline code spans resolve to existing files.
3. **Strict overlap gate (`--strict-dups`)**: enforces 0 overlapping skill directories across
   `skills/`, `skills-azure/`, and `skills-archive/` (tightened from `--max-overlap 22` on
   2026-12-18).

## Change History

### 2026-12-27 — Inventory Sync (46 Active Skills)

1. Synced `skills/` inventory count from 44 to 46 after adding `blast-radius` (#116) and prior
   skill additions.

### 2026-12-21 — Archive 28 Azure/Microsoft Skills

1. Moved all 28 manifest skills (`.copilot-for-azure-skills-manifest.json`) from `skills/` to
   `skills-archive/` via `git mv`.
2. Reduced active skill catalog from 72 to 44 skills (~4,783 estimated frontmatter tokens saved).
3. Restore any individual skill back to `skills/` only when working on Azure/Microsoft projects.

### 2026-12-18 — Redundant Mirror Cleanup

1. Confirmed `skills/` as the single authoritative source for all active skills (including all
   28 manifest skills at the time).
2. Removed all 22 redundant copies from `skills-azure/` and all 21 redundant copies from
   `skills-archive/` (43 directories, 1,710 files, ~11 MB reclaimed), retaining only each
   directory's `README.md`.
3. Tightened `.github/workflows/docs.yml` from `--max-overlap 22` to `--strict-dups` (0 overlaps
   allowed).
