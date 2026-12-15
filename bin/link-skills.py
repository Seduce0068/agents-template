#!/usr/bin/env python3
"""~/.agents/skills の各スキルを Antigravity（~/.gemini/config/skills）へ symlink する。
既存ディレクトリは上書きしない。skills CLI で追加した後の配布用。"""

import os
from pathlib import Path

src = Path.home() / ".agents/skills"
targets = [Path.home() / ".gemini/config/skills"]

created = 0
skipped = 0
for t in targets:
    t.mkdir(parents=True, exist_ok=True)
    t.chmod(0o700)
    for s in sorted(src.iterdir()):
        if not s.is_dir():
            continue
        dst = t / s.name
        if dst.exists() or dst.is_symlink():
            skipped += 1
            continue
        os.symlink(s, dst)
        created += 1

print("created:", created, "skipped:", skipped)
for t in targets:
    print(f"{t}: {len(list(t.iterdir()))} entries")
