# Engine TODO (found ad hoc)

- **Ripple at default settings:** both engines overstate the showcase buck's output ripple at defaults (TS +39%, LTspice +48% against the converged 5.29 mV), because the ESR spikes at switching edges are under-resolved. Consider adding switch-event breakpoints to the LTE estimate so peak values are captured without tightening tolerances.
- **Showcase buck at reltol=1e-5:** LTspice fails to find the operating point (gmin and source stepping both fail) and ran for over 100 min. TurboSpice converges in 83 s. Robustness win; good benchmark case.
