"""Simulator app v0: a local web app with a netlist editor and waveform plots.

    python3 tools/netlist-lab/server.py [port]        then open http://localhost:8000

The browser sends a SPICE netlist; the server validates it (netlist.py), runs ngspice in a
throwaway directory, and returns the waveforms as JSON. Supported analyses: .tran, .ac, .dc.

The backend is ngspice for now. When the project's own engine (`ecsim`) can parse netlists
(roadmap Phase 2), it becomes a second backend selectable in the page.

Standard library only. Listens on 127.0.0.1. Requests must carry a localhost Host header
and, for POST, a JSON content type and a localhost Origin, which blocks other web pages
from driving the simulator through your browser.
"""

import json
import os
import shutil
import subprocess
import sys
import tempfile
from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

from netlist import NetlistError, parse_wrdata, validate_netlist

HERE = Path(__file__).resolve().parent
TIMEOUT_S = 20
MAX_BODY = 100_000
LOG_LIMIT = 3000

CONTROL = """
.control
set wr_singlescale
set wr_vecnames
run
wrdata out.txt all
quit
.endc
.end
"""

EXAMPLES = [
    {
        "name": "RC low-pass: step response (transient)",
        "netlist": """RC low-pass step response
V1 in 0 PULSE(0 1 0 1n 1n 1 2)
R1 in out 1k
C1 out 0 1u
.tran 10u 5m
.meas tran v_at_tau FIND v(out) AT=1m
""",
    },
    {
        "name": "Series RLC: ringing (transient)",
        "netlist": """Series RLC ringing
V1 in 0 PULSE(0 1 0 1n 1n 1 2)
R1 in a 10
L1 a out 1m
C1 out 0 1u
.tran 2u 2m
""",
    },
    {
        "name": "RC low-pass: Bode plot (AC)",
        "netlist": """RC low-pass frequency response
V1 in 0 AC 1
R1 in out 1k
C1 out 0 1u
.ac dec 20 1 100k
""",
    },
    {
        "name": "Voltage divider (DC sweep)",
        "netlist": """Voltage divider
V1 in 0 5
R1 in out 1k
R2 out 0 2k
.dc V1 0 5 0.25
""",
    },
    {
        "name": "Half-wave rectifier with diode (nonlinear)",
        "netlist": """Half-wave rectifier
V1 in 0 SIN(0 5 50)
D1 in out DX
R1 out 0 1k
C1 out 0 10u
.model DX D(IS=1e-14 N=1.05)
.tran 0.1m 60m
""",
    },
]


def _limit_resources():
    """Run in the child process before ngspice starts (Linux): cap memory, CPU and file size."""
    import resource

    resource.setrlimit(resource.RLIMIT_AS, (3 * 1024**3, 3 * 1024**3))
    resource.setrlimit(resource.RLIMIT_CPU, (TIMEOUT_S + 5, TIMEOUT_S + 5))
    resource.setrlimit(resource.RLIMIT_FSIZE, (200 * 1024**2, 200 * 1024**2))


class SimulationFailed(Exception):
    def __init__(self, message, log=""):
        super().__init__(message)
        self.log = log


def run_ngspice(clean_netlist):
    if shutil.which("ngspice") is None:
        raise SimulationFailed("ngspice is not installed (sudo apt install ngspice)")
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        (work / "circuit.cir").write_text(clean_netlist + CONTROL, encoding="ascii")
        # Minimal environment: no user startup files are read (HOME points to the temp dir).
        env = {"PATH": os.environ.get("PATH", "/usr/bin:/bin"), "HOME": tmp, "LANG": "C"}
        try:
            proc = subprocess.run(
                # Not batch mode (-b): batch mode would run the analysis once by itself and
                # a second time from our `run` command. stdin is closed so it never waits.
                ["ngspice", "circuit.cir"],
                cwd=work,
                stdin=subprocess.DEVNULL,
                capture_output=True,
                text=True,
                timeout=TIMEOUT_S,
                env=env,
                check=False,  # success is judged by the output file, not the exit code
                preexec_fn=_limit_resources,
            )
        except subprocess.TimeoutExpired:
            raise SimulationFailed(
                f"the simulation took longer than {TIMEOUT_S} s; try a shorter time or fewer points"
            ) from None
        log = (proc.stdout + proc.stderr).strip()[-LOG_LIMIT:]
        out = work / "out.txt"
        if not out.exists() or out.stat().st_size == 0:
            raise SimulationFailed("ngspice could not simulate this netlist (see log)", log)
        return out.read_text(), log


def simulate(netlist_text, backend):
    if backend != "ngspice":
        raise NetlistError(f"backend '{backend}' is not available yet (planned for roadmap Phase 2)")
    clean, analysis = validate_netlist(netlist_text)
    data, log = run_ngspice(clean)
    result = parse_wrdata(data, analysis)
    result["log"] = log
    return result


class Handler(BaseHTTPRequestHandler):
    def _send(self, status, body, content_type):
        self.send_response(status)
        self.send_header("Content-Type", content_type)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        self.end_headers()
        self.wfile.write(body)

    def _json(self, status, payload):
        self._send(status, json.dumps(payload).encode(), "application/json")

    def _allowed_hosts(self):
        port = self.server.server_port
        return {f"localhost:{port}", f"127.0.0.1:{port}"}

    def _host_ok(self):
        return self.headers.get("Host", "") in self._allowed_hosts()

    def do_GET(self):
        if not self._host_ok():
            return self._json(403, {"error": "forbidden host"})
        if self.path == "/":
            self._send(200, (HERE / "index.html").read_bytes(), "text/html; charset=utf-8")
        elif self.path == "/api/examples":
            self._json(200, EXAMPLES)
        else:
            self._json(404, {"error": "not found"})

    def do_POST(self):
        if not self._host_ok():
            return self._json(403, {"error": "forbidden host"})
        origin = self.headers.get("Origin")
        if origin is not None and origin not in {f"http://{h}" for h in self._allowed_hosts()}:
            return self._json(403, {"error": "forbidden origin"})
        if self.path != "/api/run":
            return self._json(404, {"error": "not found"})
        if not self.headers.get("Content-Type", "").startswith("application/json"):
            return self._json(415, {"error": "expected application/json"})
        try:
            length = int(self.headers.get("Content-Length", "0"))
        except ValueError:
            return self._json(400, {"error": "bad Content-Length"})
        if length <= 0 or length > MAX_BODY:
            return self._json(413, {"error": "request body missing or too large"})
        try:
            body = json.loads(self.rfile.read(length))
            netlist_text = body["netlist"]
            backend = body.get("backend", "ngspice")
        except (ValueError, KeyError, TypeError):
            return self._json(400, {"error": "expected JSON like {\"netlist\": \"...\"}"})
        try:
            self._json(200, simulate(netlist_text, backend))
        except NetlistError as exc:
            self._json(400, {"error": str(exc)})
        except SimulationFailed as exc:
            self._json(422, {"error": str(exc), "log": exc.log})
        except OSError as exc:
            self._json(500, {"error": f"server error: {exc}"})

    def log_message(self, fmt, *args):
        pass


def main():
    port = int(sys.argv[1]) if len(sys.argv) > 1 else 8000
    server = ThreadingHTTPServer(("127.0.0.1", port), Handler)
    print(f"Simulator app running at http://localhost:{port}  (Ctrl+C to stop)")
    try:
        server.serve_forever()
    except KeyboardInterrupt:
        print("\nstopped")


if __name__ == "__main__":
    main()
