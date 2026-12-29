# Skill Hygiene & Duplication Audit

On 2026-12-28, after verifying the exact target list, the unused Azure skill archives and their
manifest were removed to keep them from polluting Gemini Notebook sync and causing Azure skill
misrecognition from stale catalog entries. This removed the 28-skill Azure/Microsoft manifest,
the README-only legacy mirror directory, all 28 Azure/Microsoft skill directories from the
retired archive area, and the 7 Azure-related skill directories under `archive/skills/` (6
manifest skills plus one Python App Service deployment skill).

All 33 non-Azure archived skills under `archive/skills/` were kept. Removal used normal `git rm`
(1,361 files), so full file history remains in Git without any history rewrite.

Earlier hygiene passes consolidated duplicate copies on 2026-12-18 and moved 28 Azure/Microsoft
skills out of the always-on catalog into an archive on 2026-12-21 to reduce context overhead.
Those records remain available in Git history.

## Current Inventory (2026-12-28)

| Directory | Skill Count | Overlap with `skills/` | Status |
| --- | ---: | ---: | --- |
| `skills/` | 46 | — (canonical) | Active skills loaded into always-on catalog |
| `archive/skills/` | 33 | 0 | Retired non-Azure skills kept out of the always-on catalog |

## Automated CI Gate (`.github/scripts/check-skills.rs`)

`.github/workflows/docs.yml` runs `.github/scripts/check-skills.rs` on every push and PR:

1. **Frontmatter validation**: verifies every `skills/<name>/SKILL.md` exists, has valid YAML
   frontmatter, matches `name: <name>`, and provides a non-empty `description`.
2. **Relative link validation**: verifies relative Markdown links outside fenced code blocks and
   inline code spans resolve to existing files.
3. **Strict overlap gate (`--strict-dups`)**: enforces 0 overlapping skill directories across
   `skills/` and `archive/skills/`.

## Change History

### 2026-12-28 — Remove Azure Skill Archives

1. Verified that the 28 retired archive directories exactly matched the manifest and that
   `archive/skills/` contained 7 Azure/Microsoft skill directories (6 manifest skills plus one
   Python App Service deployment skill).
2. Removed the manifest, legacy mirror directory, Azure archive directories, and stale README
   with normal `git rm`, preserving all 33 non-Azure skills under `archive/skills/`.
3. Updated README, license notes, archive index, hygiene audit, and `check-skills.rs` (overlap
   gate now audits `skills/` against `archive/skills/`) to remove stale references.

### 2026-12-27 — Inventory Sync (46 Active Skills)

1. Synced `skills/` inventory count from 44 to 46 after adding `blast-radius` (#116) and prior
   skill additions.

### 2026-12-21 — Archive 28 Azure/Microsoft Skills

1. Moved all 28 Azure/Microsoft manifest skills from `skills/` to an archive directory via
   `git mv`.
2. Reduced active skill catalog from 72 to 44 skills (~4,783 estimated frontmatter tokens saved).
3. Restore any individual skill back to `skills/` only when working on Azure/Microsoft projects.

### 2026-12-18 — Redundant Mirror Cleanup

1. Confirmed `skills/` as the single authoritative source for all active skills (including all
   28 manifest skills at the time).
2. Removed 43 redundant Azure skill copies across the legacy mirror and archive directories
   (1,710 files, ~11 MB reclaimed), retaining only each directory's `README.md`.
3. Tightened `.github/workflows/docs.yml` from `--max-overlap 22` to `--strict-dups` (0 overlaps
   allowed).
