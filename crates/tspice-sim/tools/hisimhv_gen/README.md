# HiSIM_HV translation scripts

`src/devices/hisimhv/{defs,setup,temp,eval,load,acld}.rs` are generated from the
HiSIM_HV 1.2.1 C sources (ngspice `src/spicelib/devices/hisimhv` at commit
1906903fb4) by a mechanical C-to-Rust statement translator plus the patches in
`fixes.py`/`patch_*.py`; `mod.rs` and `util.rs` are written by hand.

    HV_SRC=/path/to/hisimhv python3 build.py
