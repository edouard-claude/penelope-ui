"""Actualise les commandes depuis le moteur Pénélope."""
import json
import pathlib
import re

root = pathlib.Path(__file__).resolve().parents[1]
source = root.parent / "penelope/crates/penelope-telegram/src/commands.rs"
if source.exists():
    items = re.findall(r'\bc\(\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*"([^"]+)",\s*m::(\w+)', source.read_text())
    assert len(items) == len(re.findall(r'\bc\(\s*"',source.read_text()))
    (root / "assets/commands.json").write_text(json.dumps(items,ensure_ascii=False,indent=1))
    print(len(items),"commandes")
