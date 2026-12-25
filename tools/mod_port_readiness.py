#!/usr/bin/env python3
"""Mod port readiness: what a mod needs against what the mod API has.

A mod port is usually blocked by a hook, event or data-map the mod relies on
that the Horizon mod API does not expose. Finding those one at a time, by
reading the API and the mod, is slow and easy to get wrong. This tool answers
the question up front: given the symbols a mod references, which of them the
mod API already covers, and which are gaps.

The source of truth for "what the API has" is the hook catalog: the bodiless
hook declarations in `crates/horizon-mod-vocab/src/hooks/*.rs`. Each hook is a
method marked `#[hook(side = "...", contract = "...", neoforge = "...", ...)]`
and may name its NeoForge, Fabric and Paper counterparts. The counterpart names
are what a Java/Fabric/Paper mod would reference, so they are the match key.
The catalog is read from source, not from a build, so the tool needs no Rust
toolchain and stays in step with the declarations automatically.

A counterpart value of `none (...)` means the hook has no counterpart on that
loader and is Horizon-only; it is not a match key. A mod that needs a hook with
no counterpart cannot be expressed as a symbol reference, so it is reported by
`--list` only.

Usage:
    python tools/mod_port_readiness.py --list                       # full catalog
    python tools/mod_port_readiness.py --symbols needs.txt          # check a list
    python tools/mod_port_readiness.py --mod /path/to/mod/src       # scan a mod
    python tools/mod_port_readiness.py --mod ... --json             # machine output
    python tools/mod_port_readiness.py --symbols needs.txt --cover  # also list
                                                    # the Horizon hook to use

`--symbols` takes one symbol per line (a NeoForge/Fabric/Paper event or
`Class.method`). `--mod` scans a directory of mod source for symbol references
(Java/Kotlin/Rust) and checks every distinct reference it finds. A reference is
matched exactly against a counterpart name; a bare class name also reports the
counterpart methods that exist under it, so a porter can see what a class
offers before choosing the method.

This covers hooks and events, the surface most ports are blocked on. Data maps,
registry keys, capabilities and Parts are separate surfaces; a gap here means
"no hook carries this counterpart", not "the API has nothing for it".
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from collections import defaultdict
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
HOOKS_DIR = ROOT / "crates/horizon-mod-vocab/src/hooks"

# Match a `#[hook(` attribute and its balanced body up to the closing `)]`.
# Attribute bodies may span several lines and contain nested parentheses in
# string values, so the body is read to the first `)]` that closes the bracket.
_HOOK_ATTR_RE = re.compile(r"#\[hook\((.*?)\)\]", re.DOTALL)
_FN_RE = re.compile(r"\bfn\s+([a-z_][a-z0-9_]*)\s*\(")
# A counterpart field: `neoforge = "..."`, `fabric = "..."`, `paper = "..."`.
_COUNTERPART_RE = re.compile(r'\b(neoforge|fabric|paper)\s*=\s*"([^"]*)"')
_SIDE_RE = re.compile(r'\bside\s*=\s*"([^"]*)"')
_CONTRACT_RE = re.compile(r'\bcontract\s*=\s*"([^"]*)"')

# A "none (...)" counterpart is Horizon-only and is not a match key.
_NONE_RE = re.compile(r"^none\s*\(")

# Loader/bus names that end in "Event" but are not game events a mod listens to
# (NeoForge/Forge bus annotations, Fabric entry points). Excluded from the bare
# `*Event` class check so they are not reported as gaps.
_LOADER_EVENT_NOISE = {
    "SubscribeEvent",
}


@dataclass
class Hook:
    """One hook declaration: its Rust name, side, contract and counterparts."""

    name: str
    side: str
    contract: str
    file: str
    line: int
    counterparts: list[str] = field(default_factory=list)  # neoforge/fabric/paper names


def _first_line(text: str, start: int) -> int:
    """1-based line number of the first line at or after byte offset `start`."""
    return text.count("\n", 0, start) + 1


def parse_hooks(source: str, file: str = "") -> list[Hook]:
    """Parse hook declarations from one file's source.

    Returns one `Hook` per `#[hook(...)]` attribute, in source order. The hook's
    Rust name is the `fn` that follows the attribute. Counterpart values that are
    `none (...)` are dropped: they name no match key.
    """
    hooks: list[Hook] = []
    for match in _HOOK_ATTR_RE.finditer(source):
        body = match.group(1)
        attr_start = match.start()
        # The `fn` that carries this attribute is the first one after the `)]`.
        fn_match = _FN_RE.search(source, match.end())
        if fn_match is None:
            continue
        name = fn_match.group(1)

        side_match = _SIDE_RE.search(body)
        contract_match = _CONTRACT_RE.search(body)
        counterparts: list[str] = []
        for kind, value in _COUNTERPART_RE.findall(body):
            value = value.strip()
            if _NONE_RE.match(value):
                continue
            counterparts.append(value)

        hooks.append(
            Hook(
                name=name,
                side=side_match.group(1) if side_match else "",
                contract=contract_match.group(1) if contract_match else "",
                file=file,
                line=_first_line(source, attr_start),
                counterparts=counterparts,
            )
        )
    return hooks


def catalog(hooks_dir: Path | None = None) -> list[Hook]:
    """Read every hook declaration under the hooks directory."""
    hooks_dir = hooks_dir or HOOKS_DIR
    hooks: list[Hook] = []
    for path in sorted(hooks_dir.glob("*.rs")):
        source = path.read_text(encoding="utf-8")
        hooks.extend(parse_hooks(source, file=str(path.relative_to(ROOT))))
    return hooks


def index(hooks: list[Hook]) -> dict[str, list[Hook]]:
    """Map each counterpart name to the hooks that carry it."""
    index: dict[str, list[Hook]] = defaultdict(list)
    for hook in hooks:
        for name in hook.counterparts:
            index[name].append(hook)
    return index


# --- scanning a mod for the symbols it references ---------------------------

# A symbol reference in mod source: a bare class or `Class.method`, written
# with a dot or a `$` for inner classes, or a PascalCase / camelCase identifier
# that looks like an API symbol. Java/Kotlin imports and Rust paths both reduce
# to these. We deliberately scan broadly and let the matcher decide.
_SYMBOL_RE = re.compile(
    r"\b([A-Z][A-Za-z0-9_]*(?:\.[A-Za-z_][A-Za-z0-9_]*)*)\b"
)

# Skip identifiers that are language/framework noise, not API symbols.
_SKIP = {
    "None", "Some", "Ok", "Err", "Result", "Vec", "String", "Box", "Rc", "Arc",
    "Self", "Self", "true", "false",
}


def scan_symbols(root: Path) -> set[str]:
    """Collect distinct API-looking symbol references under a mod source tree."""
    symbols: set[str] = set()
    for path in sorted(root.rglob("*")):
        if not path.is_file():
            continue
        if path.suffix not in {".java", ".kt", ".rs", ".toml"}:
            continue
        try:
            text = path.read_text(encoding="utf-8", errors="ignore")
        except OSError:
            continue
        for match in _SYMBOL_RE.finditer(text):
            symbol = match.group(1)
            head = symbol.split(".")[0]
            if head in _SKIP or len(symbol) < 3:
                continue
            symbols.add(symbol)
    return symbols


# --- matching ----------------------------------------------------------------


@dataclass
class Verdict:
    symbol: str
    status: str  # "available", "class-partial", "gap"
    hooks: list[Hook] = field(default_factory=list)


def check(symbol: str, index: dict[str, list[Hook]]) -> Verdict:
    """Classify one symbol against the catalog.

    - `available`: the exact counterpart name is carried by one or more hooks.
    - `class-partial`: the symbol is a bare event class (`*Event`); no hook
      carries it exactly, but hooks carry `Class.method` counterparts under it,
      so the class is partially covered. The matching methods are listed.
    - `gap`: a hook need with no counterpart match: either a `Class.method`
      extension no hook carries, or a bare event class with no covered methods.
    - `n/a`: a bare class that is not an event and has no methods under it in
      the catalog. These are vanilla/loader types a mod references, not hooks,
      so they are neither covered nor a gap.
    """
    symbol = symbol.strip()
    if symbol in index:
        return Verdict(symbol, "available", index[symbol])

    has_method = "." in symbol
    if not has_method and (not symbol.endswith("Event") or symbol in _LOADER_EVENT_NOISE):
        # A bare, non-event class (or a loader annotation) is a type, not a hook need.
        return Verdict(symbol, "n/a", [])

    methods = [
        hook
        for name, hooks in index.items()
        if name.startswith(symbol + ".")
        for hook in hooks
    ]
    if methods:
        # Unique by hook name; a hook can carry several counterparts.
        seen: dict[str, Hook] = {}
        for hook in methods:
            seen.setdefault(hook.name, hook)
        return Verdict(symbol, "class-partial", list(seen.values()))

    return Verdict(symbol, "gap", [])


def check_all(symbols, index: dict[str, list[Hook]]) -> list[Verdict]:
    return [check(symbol, index) for symbol in sorted(symbols)]


# --- rendering ---------------------------------------------------------------


def _hook_ref(hook: Hook) -> str:
    return f"{hook.name} ({hook.side}/{hook.contract}) {hook.file}:{hook.line}"


def render(verdicts: list[Verdict], cover: bool) -> str:
    available = [v for v in verdicts if v.status == "available"]
    partial = [v for v in verdicts if v.status == "class-partial"]
    gaps = [v for v in verdicts if v.status == "gap"]
    nota = [v for v in verdicts if v.status == "n/a"]

    lines: list[str] = []
    lines.append(f"{len(available)} available, {len(partial)} class-partial, "
                 f"{len(gaps)} gap, {len(nota)} not-a-hook, "
                 f"{len(verdicts)} checked")
    lines.append("")

    if available:
        lines.append("Available (the mod API covers these):")
        for v in available:
            lines.append(f"  [ok]   {v.symbol}")
            if cover:
                for hook in v.hooks:
                    lines.append(f"         {_hook_ref(hook)}")
        lines.append("")

    if partial:
        lines.append("Class-partial (a bare event class: some methods are covered):")
        for v in partial:
            lines.append(f"  [~]    {v.symbol}")
            if cover:
                for hook in v.hooks:
                    lines.append(f"         {_hook_ref(hook)}")
        lines.append("")

    if gaps:
        lines.append("Gaps (a hook need with no counterpart in the API):")
        for v in gaps:
            lines.append(f"  [gap]  {v.symbol}")
        lines.append("")

    if nota:
        lines.append("Not hooks (vanilla/loader types a mod references, not gaps):")
        for v in nota:
            lines.append(f"  [n/a]  {v.symbol}")

    return "\n".join(lines).rstrip() + "\n"


def render_list(index: dict[str, list[Hook]]) -> str:
    """Render the full catalog: every counterpart name and its hooks."""
    lines: list[str] = []
    lines.append(f"{len(index)} counterpart names across the hook catalog")
    lines.append("")
    for name in sorted(index):
        hooks = index[name]
        lines.append(f"{name}")
        for hook in hooks:
            lines.append(f"    {_hook_ref(hook)}")
    return "\n".join(lines).rstrip() + "\n"


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--list", action="store_true",
                       help="print the full counterpart catalog")
    group.add_argument("--symbols", metavar="FILE",
                       help="check a file of symbol names (one per line)")
    group.add_argument("--mod", metavar="DIR",
                       help="scan a mod source tree for symbol references")
    parser.add_argument("--cover", action="store_true",
                        help="list the Horizon hook to use for each match")
    parser.add_argument("--json", action="store_true",
                        help="emit machine-readable JSON")
    args = parser.parse_args(argv)

    hooks = catalog()
    idx = index(hooks)

    if args.list:
        text = render_list(idx)
        if args.json:
            print(json.dumps({name: [h.__dict__ for h in hs] for name, hs in idx.items()},
                             indent=2, sort_keys=True))
        else:
            print(text, end="")
        return 0

    if args.symbols:
        symbols = [
            line.strip()
            for line in Path(args.symbols).read_text(encoding="utf-8").splitlines()
            if line.strip() and not line.lstrip().startswith("#")
        ]
    elif args.mod:
        symbols = scan_symbols(Path(args.mod))

    verdicts = check_all(symbols, idx)

    if args.json:
        print(json.dumps(
            [{"symbol": v.symbol, "status": v.status,
              "hooks": [h.__dict__ for h in v.hooks]} for v in verdicts],
            indent=2))
    else:
        print(render(verdicts, args.cover), end="")

    # Non-zero only when there are gaps, so a porter can gate on it.
    return 1 if any(v.status == "gap" for v in verdicts) else 0


if __name__ == "__main__":
    sys.exit(main())
