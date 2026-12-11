"""Netlist validation and result parsing for the simulator app (no network, no ngspice).

Kept separate from the HTTP server so it can be unit-tested on its own.

Security note: ngspice netlists can contain commands that read files or run shell programs
(for example inside a `.control` block). The app accepts text from a web page, so it only
passes through an allowlist of directives and device letters. Everything else is rejected.
This is hardening for a tool that listens on localhost only; it is not a sandbox for
untrusted users.
"""

import math
import re

MAX_CHARS = 20_000
MAX_LINES = 400
MAX_POINTS = 4000

ALLOWED_DIRECTIVES = {
    ".tran",
    ".ac",
    ".dc",
    ".param",
    ".model",
    ".subckt",
    ".ends",
    ".ic",
    ".nodeset",
    ".option",
    ".options",
    ".temp",
    ".meas",
    ".measure",
    ".global",
    ".func",
    ".end",
}
ANALYSES = {".tran": "tran", ".ac": "ac", ".dc": "dc"}
ALLOWED_DEVICES = set("rclvidqmjkefghxtbsw")
FORBIDDEN_TEXT = re.compile(r'file|["`]', re.IGNORECASE)


class NetlistError(Exception):
    """The netlist was rejected or the simulator output could not be understood."""


def validate_netlist(text):
    """Check a netlist and return (cleaned_text, analysis) where analysis is tran/ac/dc."""
    if not isinstance(text, str):
        raise NetlistError("netlist must be text")
    if len(text) > MAX_CHARS:
        raise NetlistError(f"netlist is too long (limit {MAX_CHARS} characters)")
    if any(ord(ch) > 126 or (ord(ch) < 32 and ch not in "\n\r\t") for ch in text):
        raise NetlistError("use plain ASCII characters only (write u instead of the micro sign)")

    lines = text.replace("\r\n", "\n").replace("\r", "\n").split("\n")
    if len(lines) > MAX_LINES:
        raise NetlistError(f"netlist has too many lines (limit {MAX_LINES})")
    if not lines or not lines[0].strip():
        raise NetlistError("the first line must be a title (any text), as in every SPICE netlist")
    if lines[0].lstrip().startswith("."):
        raise NetlistError("the first line is the title, so it must not start with '.'")

    analysis = None
    # The title and every comment are rewritten as plain text. ngspice gives some comment
    # forms (for example lines starting with '*#') a special meaning, so none are passed on.
    title = "".join(ch for ch in lines[0] if ch.isalnum() or ch in " _-.,:()+/=").strip()
    kept = [title or "circuit"]
    previous_logical = None  # the last directive or device line, for '+' continuations
    for number, raw in enumerate(lines[1:], start=2):
        line = raw.strip()
        if not line:
            kept.append("")
            continue
        if line.startswith("*"):
            kept.append("*")
            continue
        if line.startswith("+"):
            if previous_logical is None:
                raise NetlistError(f"line {number}: '+' continues a previous line, but there is none")
            logical = previous_logical + " " + line[1:]
            _check_text(logical, number)
            kept.append("+ " + line[1:].strip())
            continue
        logical = line
        _check_text(logical, number)
        first = logical.split()[0].lower()
        if first.startswith("."):
            if first not in ALLOWED_DIRECTIVES:
                hint = " (use .tran, .ac or .dc)" if first == ".op" else ""
                raise NetlistError(f"line {number}: directive '{first}' is not allowed{hint}")
            if first == ".end":
                continue  # the app adds its own .end
            if first in ANALYSES:
                if analysis is not None:
                    raise NetlistError(f"line {number}: only one analysis (.tran, .ac or .dc) is supported")
                analysis = ANALYSES[first]
        elif first[0] not in ALLOWED_DEVICES:
            raise NetlistError(f"line {number}: device type '{first[0].upper()}' is not allowed")
        previous_logical = logical
        kept.append(" ".join(logical.split()))
    if analysis is None:
        raise NetlistError("add exactly one analysis line: .tran, .ac or .dc")
    return "\n".join(kept) + "\n", analysis


def _check_text(logical, number):
    if FORBIDDEN_TEXT.search(logical):
        raise NetlistError(f"line {number}: the words 'file' and quote characters are not allowed")


def display_name(name):
    """ngspice names: node 'out' -> v(out); branch 'v1#branch' -> i(v1)."""
    if name.endswith("#branch"):
        return f"i({name[: -len('#branch')]})"
    return f"v({name})"


def _clean(x):
    return float(x) if math.isfinite(x) else None


def _decimate(indices):
    n = len(indices)
    if n <= MAX_POINTS:
        return indices
    step = (n - 1) / (MAX_POINTS - 1)
    return [indices[round(i * step)] for i in range(MAX_POINTS)]


def parse_wrdata(text, analysis):
    """Turn ngspice `wrdata` output (with wr_singlescale and wr_vecnames) into plain data."""
    rows_text = [line for line in text.splitlines() if line.strip()]
    if len(rows_text) < 2:
        raise NetlistError("the simulator produced no data")
    header = rows_text[0].split()
    try:
        rows = [[float(v) for v in line.split()] for line in rows_text[1:]]
    except ValueError:
        raise NetlistError("could not read the simulator output") from None
    if any(len(r) != len(header) for r in rows):
        raise NetlistError("unexpected simulator output format")

    xname, rest = header[0], header[1:]
    complex_data = analysis == "ac"
    if complex_data:
        if len(rest) % 2:
            raise NetlistError("unexpected AC output format")
        names = rest[0::2]
    else:
        names = rest

    keep = _decimate(list(range(len(rows))))
    x = [_clean(rows[i][0]) for i in keep]
    traces, phase_traces = [], []
    for k, name in enumerate(names):
        if name == xname:
            continue
        label = display_name(name)
        if complex_data:
            re_col, im_col = 1 + 2 * k, 2 + 2 * k
            mag = [20 * math.log10(max(math.hypot(rows[i][re_col], rows[i][im_col]), 1e-300)) for i in keep]
            ph = [math.degrees(math.atan2(rows[i][im_col], rows[i][re_col])) for i in keep]
            traces.append({"name": label, "y": [_clean(v) for v in mag]})
            phase_traces.append({"name": label, "y": [_clean(v) for v in ph]})
        else:
            col = 1 + k
            traces.append({"name": label, "y": [_clean(rows[i][col]) for i in keep]})

    xlabel = {"tran": "time (s)", "ac": "frequency (Hz)"}.get(analysis, f"{xname} (sweep)")
    result = {"analysis": analysis, "xlabel": xlabel, "x": x, "traces": traces}
    if complex_data:
        result["traces_phase"] = phase_traces
    return result
