# Netlist lab (ngspice reference tool)

A local web app: type a SPICE netlist, press **Run**, see the waveforms. Supports
`.tran` (time), `.ac` (frequency, magnitude and phase) and `.dc` (sweep). Hover over the
plot to read values. The engine is **ngspice**, the reference simulator of this project.
When the project's own engine (`ecsim`) can parse netlists (roadmap Phase 2), it becomes a
second option in the "Engine" dropdown, and you can compare the two on the same circuit.

## Run (Linux / WSL)

```
sudo apt install -y ngspice          # once
python3 tools/netlist-lab/server.py    # from the repository root
```

Open http://localhost:8000. Stop with Ctrl+C. Another port: `... server.py 8080`.

## Tests

```
cd tools/netlist-lab
python3 -m unittest -v        # 17 tests, no ngspice needed
```

## Safety rules (read before changing the server)

ngspice netlists can contain commands that read files or run programs. Because the app
accepts netlist text from a web page, `netlist.py` only passes through:

- an allowlist of directives (`.tran .ac .dc .param .model .subckt .ends .ic .nodeset
  .option .options .temp .meas .measure .global .func .end`) and device letters,
- plain ASCII, up to 20,000 characters and 400 lines,
- no `file`, no quote characters, and every comment and the title rewritten as plain text.

The server listens on `127.0.0.1` only, checks the `Host` and `Origin` headers, runs
ngspice in a throwaway directory with a minimal environment, and limits time (20 s),
memory, CPU and file size. This is hardening for a **local, single-user tool**, not a
sandbox for untrusted users: do not expose it to a network.

## Known limits (v0)

- One analysis per run. `.op` is not supported (use `.dc`).
- Plots are decimated to 4000 points, so very narrow spikes in huge runs may be missed.
- Static page, standard library only. The final dashboard will be built in `web/`.
