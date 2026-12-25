"""The mod port readiness tool: parse the hook catalog and match a mod's needs."""
import unittest
from pathlib import Path
from tempfile import TemporaryDirectory

from tools.mod_port_readiness import (
    check,
    check_all,
    catalog,
    index,
    parse_hooks,
    scan_symbols,
)

ROOT = Path(__file__).resolve().parents[1]


def _hook(name, **attrs):
    """Build a one-hook declaration source from attribute pairs."""
    body = ", ".join(f'{k} = "{v}"' for k, v in attrs.items())
    return f"pub trait Hooks {{\n    #[hook({body})]\n    fn {name}();\n}}\n"


class ParseHooks(unittest.TestCase):
    def test_reads_name_side_contract_and_counterpart(self):
        source = _hook("animal_tame", side="server", contract="cancel",
                       neoforge="AnimalTameEvent")
        hooks = parse_hooks(source, file="hooks/animal_tame.rs")
        self.assertEqual(len(hooks), 1)
        hook = hooks[0]
        self.assertEqual(hook.name, "animal_tame")
        self.assertEqual(hook.side, "server")
        self.assertEqual(hook.contract, "cancel")
        self.assertEqual(hook.counterparts, ["AnimalTameEvent"])
        self.assertEqual(hook.file, "hooks/animal_tame.rs")

    def test_multiline_attribute_is_parsed(self):
        source = (
            "pub trait Hooks {\n"
            "    #[hook(\n"
            "        side = \"client\",\n"
            "        contract = \"listen\",\n"
            "        neoforge = \"AddAttributeTooltipsEvent\",\n"
            "        cancellable = false\n"
            "    )]\n"
            "    fn add_attribute_tooltips();\n"
            "}\n"
        )
        hooks = parse_hooks(source)
        self.assertEqual(len(hooks), 1)
        self.assertEqual(hooks[0].name, "add_attribute_tooltips")
        self.assertEqual(hooks[0].side, "client")
        self.assertEqual(hooks[0].counterparts, ["AddAttributeTooltipsEvent"])

    def test_none_counterpart_is_not_a_match_key(self):
        source = _hook("foo", side="server", contract="listen",
                       neoforge="none (NeoForge has no such event)")
        hooks = parse_hooks(source)
        self.assertEqual(hooks[0].counterparts, [])

    def test_fabric_and_paper_counterparts_are_collected(self):
        source = _hook("bar", side="both", contract="listen",
                       neoforge="BarEvent", fabric="FabricBarEvent",
                       paper="PaperBarEvent")
        hooks = parse_hooks(source)
        self.assertEqual(hooks[0].counterparts,
                         ["BarEvent", "FabricBarEvent", "PaperBarEvent"])

    def test_two_hooks_in_one_file(self):
        source = (
            _hook("a", side="server", contract="listen", neoforge="AEvent")
            + _hook("b", side="client", contract="cancel", neoforge="BEvent")
        )
        hooks = parse_hooks(source)
        self.assertEqual([h.name for h in hooks], ["a", "b"])


class Check(unittest.TestCase):
    def _index(self, **hooks):
        return index([h for h in hooks.values()])

    def test_exact_counterpart_is_available(self):
        hook = parse_hooks(_hook("animal_tame", side="server", contract="cancel",
                                 neoforge="AnimalTameEvent"))[0]
        verdict = check("AnimalTameEvent", self._index(animal_tame=hook))
        self.assertEqual(verdict.status, "available")
        self.assertEqual([h.name for h in verdict.hooks], ["animal_tame"])

    def test_class_method_with_no_hook_is_a_gap(self):
        verdict = check("LivingEntity.doHurt", self._index())
        self.assertEqual(verdict.status, "gap")

    def test_bare_event_class_with_covered_methods_is_class_partial(self):
        hook = parse_hooks(_hook("use_item", side="both", contract="cancel",
                                 neoforge="LivingEntityUseItemEvent.Start"))[0]
        verdict = check("LivingEntityUseItemEvent", self._index(use_item=hook))
        self.assertEqual(verdict.status, "class-partial")
        self.assertEqual([h.name for h in verdict.hooks], ["use_item"])

    def test_bare_event_class_with_no_methods_is_a_gap(self):
        verdict = check("UnknownEvent", self._index())
        self.assertEqual(verdict.status, "gap")

    def test_bare_non_event_class_is_not_a_hook(self):
        # A vanilla type a mod references is not a hook need, even if uncovered.
        self.assertEqual(check("ItemStack", self._index()).status, "n/a")
        self.assertEqual(check("LivingEntity", self._index()).status, "n/a")

    def test_loader_annotation_is_not_a_hook(self):
        self.assertEqual(check("SubscribeEvent", self._index()).status, "n/a")


class ScanSymbols(unittest.TestCase):
    def test_collects_distinct_symbols_from_a_tree(self):
        with TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "a.java").write_text(
                "class A { AnimalTameEvent e; ItemStack s; }", encoding="utf-8")
            (root / "b.rs").write_text("fn f(x: LivingEntity) {}", encoding="utf-8")
            symbols = scan_symbols(root)
        self.assertIn("AnimalTameEvent", symbols)
        self.assertIn("ItemStack", symbols)
        self.assertIn("LivingEntity", symbols)


class RealCatalog(unittest.TestCase):
    """A smoke test against the shipped declarations, not a fixture."""

    def test_catalog_parses_and_indexes(self):
        hooks = catalog()
        self.assertGreater(len(hooks), 900)
        idx = index(hooks)
        # A well-known NeoForge event is carried by a hook.
        self.assertIn("AnimalTameEvent", idx)
        # Every indexed name carries at least one hook, and the catalog has a
        # substantial set of counterpart names to match against.
        self.assertGreater(len(idx), 300)
        for name, hooks_for_name in idx.items():
            self.assertTrue(hooks_for_name, name)
        # Some hooks are Horizon-only: they declare no loader counterpart, so
        # they are in the catalog but carry no match key.
        self.assertTrue(any(not h.counterparts for h in hooks))

    def test_known_symbol_is_available_and_unknown_is_gap(self):
        idx = index(catalog())
        self.assertEqual(check("AnimalTameEvent", idx).status, "available")
        self.assertEqual(check("DefinitelyNotARealModEvent", idx).status, "gap")

    def test_check_all_is_sorted_and_stable(self):
        idx = index(catalog())
        verdicts = check_all({"AnimalTameEvent", "ZedEvent"}, idx)
        self.assertEqual([v.symbol for v in verdicts],
                         ["AnimalTameEvent", "ZedEvent"])


if __name__ == "__main__":
    unittest.main()
