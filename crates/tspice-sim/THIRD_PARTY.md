# Third-party code in tspice-sim

## ngspice VBIC (`src/devices/vbic.rs`)

The VBIC 1.2 equations (temperature mapping in `vbic_4T_et_cf_t`, the
current/charge evaluation in `vbic_4T_et_cf_fj`, the internal node
topology and noise sources) are ported from ngspice
`src/spicelib/devices/vbic/` (`vbictemp.c`, `vbicload.c`, `vbicsetup.c`,
`vbicnoise.c`). Only function values are ported; the derivatives come from
our dual-number arithmetic.

Original headers:

    Copyright 1990 Regents of the University of California.  All rights reserved.
    Author: 1985 Thomas L. Quarles
    Model Author: 1995 Colin McAndrew Motorola
    Spice3 Implementation: 2003 Dietmar Warning DAnalyse GmbH

ngspice is distributed under the Modified BSD license:

    Copyright 1985 - 2018, Regents of the University of California and others

    Redistribution and use in source and binary forms, with or without modification,
    are permitted provided that the following conditions are met:

    1. Redistributions of source code must retain the above copyright notice,
    this list of conditions and the following disclaimer.

    2. Redistributions in binary form must reproduce the above copyright notice,
    this list of conditions and the following disclaimer in the documentation
    and/or other materials provided with the distribution.

    3. Neither the name of the copyright holder nor the names of its
    contributors may be used to endorse or promote products derived from this
    software without specific prior written permission.

    THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS "AS IS"
    AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT LIMITED TO, THE
    IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR A PARTICULAR PURPOSE
    ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT HOLDER OR CONTRIBUTORS BE
    LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL, SPECIAL, EXEMPLARY, OR
    CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT LIMITED TO, PROCUREMENT OF
    SUBSTITUTE GOODS OR SERVICES; LOSS OF USE, DATA, OR PROFITS; OR BUSINESS
    INTERRUPTION) HOWEVER CAUSED AND ON ANY THEORY OF LIABILITY, WHETHER IN
    CONTRACT, STRICT LIABILITY, OR TORT (INCLUDING NEGLIGENCE OR OTHERWISE)
    ARISING IN ANY WAY OUT OF THE USE OF THIS SOFTWARE, EVEN IF ADVISED OF THE
    POSSIBILITY OF SUCH DAMAGE.
