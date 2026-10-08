# TurboSpice TODO (from the user, 2026-10-07)

1. **Keybindings.** They should feel native on macOS, Windows and Linux (Cmd vs Ctrl, platform conventions, native menu accelerators). Users can load profiles easily: LTspice classic (XVII/IV), LTspice 26 (new), KiCad, and our own polished TurboSpice default. Profiles can be imported and exported, conflicts are detected, and a cheat sheet is available.
2. **Benchmark suite.** A large set of varied circuits, evaluating TurboSpice against LTspice, ngspice and other popular engines (Xyce, QSPICE where possible). We need a defensible way to judge "good enough / better", since no simulator is ground truth:
   - analytic references;
   - converged high-precision references;
   - consensus across engines;
   - conservation and physics checks;
   - robustness (convergence success rate);
   - speed.
3. **Integration with ~/Code/cathode.** Move circuits, or parts of them, into the simulator, and let cathode's agent use the simulator tools.
4. **High-quality simulation graphs.** Publication-quality plots, plus an LTspice style mode so screenshots of graphs look like they came from LTspice.
