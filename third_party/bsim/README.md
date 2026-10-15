# BSIM reference sources (UC Berkeley BSIM Research Group)

TurboSpice's BSIM3 and BSIM4 MOSFET models (`crates/tspice-sim/src/devices/bsim3/`,
`crates/tspice-sim/src/devices/bsim4/`) are Rust translations of the Berkeley
reference implementations kept here, unmodified, for reference and attribution:

| Directory | Model | Origin |
|---|---|---|
| `bsim3v3.3.0/` | BSIM3v3.3.0 (released 07/29/2005, Xuemei Xi) | https://www.bsim.berkeley.edu/BSIM4/BSIM3/ftpv330.zip |
| `bsim4.6.1/` | BSIM4.6.1 (released 05/18/2007) | https://www.bsim.berkeley.edu/BSIM4/BSIM461.zip |

Only the files the translation uses are included (headers, parameter tables,
setup, temperature, load, small-signal, noise, checks).

## Acknowledgment

TurboSpice's BSIM3 and BSIM4 models were developed by the **UC Berkeley BSIM
Research Group** (Prof. Chenming Hu and co-workers). Copyright 2004 and 2006
Regents of the University of California. All rights reserved.

## Terms of use

The sources are distributed by the University of California under the terms in
`bsim3v3.3.0/B3TERMS_OF_USE` and `bsim4.6.1/B4TERMS_OF_USE` (identical text):
the University grants the right to modify, copy and redistribute the software
provided that (1) the University of California code itself is not charged for,
(2) the UC Berkeley BSIM Research Group is acknowledged in the product
documentation, (3) U.S. Government export restrictions are obeyed, and (4) the
copyright notices are reproduced on any copy or modification. The translated
Rust files carry the original copyright notices in their module documentation.
These terms are permissive for TurboSpice's use; note that they are not an
OSI license; the BSIM code stays under them, separately from TurboSpice's own
license.
