"""Unit tests for netlist.py. They need no ngspice and no network.

Run from this folder:   python3 -m unittest -v
"""

import math
import unittest

from netlist import MAX_POINTS, NetlistError, display_name, parse_wrdata, validate_netlist

DIVIDER = "Divider\nV1 in 0 5\nR1 in out 1k\nR2 out 0 2k\n.dc V1 0 5 1\n"


class ValidateAccepts(unittest.TestCase):
    def test_basic_netlists_and_analysis_detection(self):
        self.assertEqual(validate_netlist(DIVIDER)[1], "dc")
        self.assertEqual(validate_netlist("T\nR1 a 0 1k\nV1 a 0 1\n.tran 1u 1m\n")[1], "tran")
        self.assertEqual(validate_netlist("T\nV1 a 0 AC 1\nR1 a 0 1k\n.ac dec 10 1 1k\n")[1], "ac")

    def test_end_card_is_removed_and_continuations_kept(self):
        clean, _ = validate_netlist("T\nV1 a 0 PULSE(0 1 0 1n 1n\n+ 1 2)\nR1 a 0 1\n.tran 1u 1m\n.end\n")
        self.assertNotIn(".end", clean.lower())
        self.assertIn("+ 1 2)", clean)

    def test_comments_and_title_are_rewritten_as_plain_text(self):
        clean, _ = validate_netlist("My title *# shell x\n* a comment\n*# shell touch /tmp/x\n" + DIVIDER.split("\n", 1)[1])
        lines = clean.split("\n")
        self.assertNotIn("#", clean)  # no '*#' command comments survive anywhere
        self.assertNotIn("*", lines[0])  # the title is plain text
        self.assertEqual(lines[1], "*")  # comments are replaced by an empty comment
        self.assertEqual(lines[2], "*")
        self.assertFalse(any("shell" in line for line in lines[1:]))

    def test_diode_model_example(self):
        text = "T\nV1 in 0 SIN(0 5 50)\nD1 in out DX\nR1 out 0 1k\n.model DX D(IS=1e-14)\n.tran 0.1m 20m\n"
        self.assertEqual(validate_netlist(text)[1], "tran")


class ValidateRejects(unittest.TestCase):
    def assert_rejected(self, text):
        with self.assertRaises(NetlistError):
            validate_netlist(text)

    def test_dangerous_directives(self):
        for directive in [".control", ".endc", ".include /etc/passwd", ".lib x y", ".csparam a=1",
                          ".osdi /tmp/x", ".hdl x", ".op", ".print tran v(a)", ".plot tran v(a)"]:
            with self.subTest(directive=directive):
                self.assert_rejected(DIVIDER + directive + "\n")

    def test_control_block_with_shell(self):
        self.assert_rejected("T\nR1 a 0 1k\n.control\nshell touch /tmp/x\n.endc\n.dc V1 0 1 1\n")

    def test_title_cannot_be_a_directive(self):
        self.assert_rejected(".control\nR1 a 0 1\n.dc V1 0 1 1\n")

    def test_forbidden_devices_and_words(self):
        self.assert_rejected(DIVIDER + "A1 in out x\n")
        self.assert_rejected(DIVIDER + "N1 in out x\n")
        self.assert_rejected(DIVIDER + "O1 in out x\n")
        self.assert_rejected("T\nV1 in 0 PWL file=/etc/passwd\nR1 in 0 1\n.tran 1u 1m\n")
        self.assert_rejected(DIVIDER + 'R3 out 0 "1k"\n')
        self.assert_rejected("T\n.param a=1\n+ file\n.dc V1 0 1 1\n")

    def test_structure_errors(self):
        self.assert_rejected("")
        self.assert_rejected("   \nR1 a 0 1\n.dc V1 0 1 1\n")
        self.assert_rejected("T\nR1 a 0 1k\n")  # no analysis
        self.assert_rejected(DIVIDER + ".tran 1u 1m\n")  # two analyses
        self.assert_rejected("T\n+ orphan continuation\nR1 a 0 1\n.dc V1 0 1 1\n")

    def test_size_and_characters(self):
        self.assert_rejected("T\n" + "* x\n" * 6000)
        self.assert_rejected("T\nC1 a 0 1µ\n.dc V1 0 1 1\n")
        self.assert_rejected("T\nR1 a 0 1\x00\n.dc V1 0 1 1\n")
        self.assert_rejected(None)


class ParseWrdata(unittest.TestCase):
    def test_transient_skips_the_repeated_time_vector(self):
        text = "time in time out v1#branch\n0 0 0 0 0\n1e-3 1 1e-3 0.5 -1e-3\n"
        data = parse_wrdata(text, "tran")
        self.assertEqual([t["name"] for t in data["traces"]], ["v(in)", "v(out)", "i(v1)"])
        self.assertEqual(data["x"], [0.0, 1e-3])
        self.assertEqual(data["traces"][1]["y"], [0.0, 0.5])
        self.assertEqual(data["xlabel"], "time (s)")

    def test_ac_magnitude_and_phase(self):
        text = "frequency frequency frequency in in\n1 1 0 0 1\n10 10 0 3 4\n"
        data = parse_wrdata(text, "ac")
        self.assertEqual([t["name"] for t in data["traces"]], ["v(in)"])
        self.assertAlmostEqual(data["traces"][0]["y"][0], 0.0)  # |j| = 1 -> 0 dB
        self.assertAlmostEqual(data["traces_phase"][0]["y"][0], 90.0)
        self.assertAlmostEqual(data["traces"][0]["y"][1], 20 * math.log10(5))
        self.assertAlmostEqual(data["traces_phase"][0]["y"][1], math.degrees(math.atan2(4, 3)))

    def test_dc_sweep_label(self):
        data = parse_wrdata("v-sweep in out v-sweep\n0 0 0 0\n1 1 0.5 1\n", "dc")
        self.assertEqual(data["xlabel"], "v-sweep (sweep)")
        self.assertEqual(len(data["traces"]), 2)

    def test_large_outputs_are_decimated_keeping_both_ends(self):
        rows = "\n".join(f"{i} {i}" for i in range(10_000))
        data = parse_wrdata("time out\n" + rows + "\n", "tran")
        self.assertEqual(len(data["x"]), MAX_POINTS)
        self.assertEqual(data["x"][0], 0.0)
        self.assertEqual(data["x"][-1], 9999.0)

    def test_non_finite_values_become_null(self):
        data = parse_wrdata("time out\n0 0\n1 nan\n2 inf\n", "tran")
        self.assertEqual(data["traces"][0]["y"], [0.0, None, None])

    def test_bad_output_is_reported(self):
        for text in ["", "time out\n", "time out\n0 abc\n", "time out\n0\n"]:
            with self.subTest(text=text), self.assertRaises(NetlistError):
                parse_wrdata(text, "tran")


class Names(unittest.TestCase):
    def test_display_name(self):
        self.assertEqual(display_name("out"), "v(out)")
        self.assertEqual(display_name("v1#branch"), "i(v1)")


if __name__ == "__main__":
    unittest.main()
