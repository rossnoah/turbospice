//! BSIM3v3.3.0 parameter checks (`b3check.c`): fatal errors stop the run (as in
//! LTspice) and some out-of-range values are reset.
//!
//! Translated from the Berkeley reference source (third_party/bsim/); see
//! third_party/bsim/README.md.
#![allow(
    non_snake_case,
    unused_parens,
    unused_assignments,
    unused_variables,
    unused_mut,
    clippy::all
)]

use super::defs::{Inst, Model, SizeDep};
use crate::devices::bsim_common::*;

/// Run the checks; messages go to `msgs`. Returns true on a fatal error.
pub fn check(
    model: &mut Model,
    here: &mut Inst,
    pParam: &mut SizeDep,
    msgs: &mut Vec<String>,
) -> bool {
    let mut Fatal_Flag: i32 = 0;

    if (pParam.nlx < -pParam.leff) {
        msgs.push(cfmt("Fatal: Nlx = %g is less than -Leff.", &[pParam.nlx]));
        Fatal_Flag = 1;
    }

    if (model.tox <= 0.0) {
        msgs.push(cfmt("Fatal: Tox = %g is not positive.", &[model.tox]));
        Fatal_Flag = 1;
    }

    if (model.toxm <= 0.0) {
        msgs.push(cfmt("Fatal: Toxm = %g is not positive.", &[model.toxm]));
        Fatal_Flag = 1;
    }

    if (model.lintnoi > pParam.leff / 2.0) {
        msgs.push(cfmt(
            "Fatal: Lintnoi = %g is too large - Leff for noise is negative.",
            &[model.lintnoi],
        ));
        Fatal_Flag = 1;
    }

    if (pParam.npeak <= 0.0) {
        msgs.push(cfmt("Fatal: Nch = %g is not positive.", &[pParam.npeak]));
        Fatal_Flag = 1;
    }
    if (pParam.nsub <= 0.0) {
        msgs.push(cfmt("Fatal: Nsub = %g is not positive.", &[pParam.nsub]));
        Fatal_Flag = 1;
    }
    if (pParam.ngate < 0.0) {
        msgs.push(cfmt(
            "Fatal: Ngate = %g Ngate is not positive.",
            &[pParam.ngate],
        ));
        Fatal_Flag = 1;
    }
    if (pParam.ngate > 1.0e25) {
        msgs.push(cfmt("Fatal: Ngate = %g Ngate is too high", &[pParam.ngate]));
        Fatal_Flag = 1;
    }
    if (pParam.xj <= 0.0) {
        msgs.push(cfmt("Fatal: Xj = %g is not positive.", &[pParam.xj]));
        Fatal_Flag = 1;
    }

    if (pParam.dvt1 < 0.0) {
        msgs.push(cfmt("Fatal: Dvt1 = %g is negative.", &[pParam.dvt1]));
        Fatal_Flag = 1;
    }

    if (pParam.dvt1w < 0.0) {
        msgs.push(cfmt("Fatal: Dvt1w = %g is negative.", &[pParam.dvt1w]));
        Fatal_Flag = 1;
    }

    if (pParam.w0 == -pParam.weff) {
        msgs.push(cfmt(
            "Fatal: (W0 + Weff) = 0.0 causing divided-by-zero.",
            &[],
        ));
        Fatal_Flag = 1;
    }

    if (pParam.dsub < 0.0) {
        msgs.push(cfmt("Fatal: Dsub = %g is negative.", &[pParam.dsub]));
        Fatal_Flag = 1;
    }
    if (pParam.b1 == -pParam.weff) {
        msgs.push(cfmt(
            "Fatal: (B1 + Weff) = 0.0 causing divided-by-zero.",
            &[],
        ));
        Fatal_Flag = 1;
    }
    if (pParam.u0temp <= 0.0) {
        msgs.push(cfmt(
            "Fatal: u0 at current temperature = %g is not positive.",
            &[pParam.u0temp],
        ));
        Fatal_Flag = 1;
    }

    if (pParam.delta < 0.0) {
        msgs.push(cfmt(
            "Fatal: Delta = %g is less than zero.",
            &[pParam.delta],
        ));
        Fatal_Flag = 1;
    }

    if (pParam.vsattemp <= 0.0) {
        msgs.push(cfmt(
            "Fatal: Vsat at current temperature = %g is not positive.",
            &[pParam.vsattemp],
        ));
        Fatal_Flag = 1;
    }

    if (pParam.pclm <= 0.0) {
        msgs.push(cfmt("Fatal: Pclm = %g is not positive.", &[pParam.pclm]));
        Fatal_Flag = 1;
    }

    if (pParam.drout < 0.0) {
        msgs.push(cfmt("Fatal: Drout = %g is negative.", &[pParam.drout]));
        Fatal_Flag = 1;
    }

    if (pParam.pscbe2 <= 0.0) {
        msgs.push(cfmt(
            "Warning: Pscbe2 = %g is not positive.",
            &[pParam.pscbe2],
        ));
    }

    if (model.unitLengthSidewallJctCap > 0.0 || model.unitLengthGateSidewallJctCap > 0.0) {
        if (here.drainPerimeter < pParam.weff) {
            msgs.push(cfmt(
                "Warning: Pd = %g is less than W.",
                &[here.drainPerimeter],
            ));
        }
        if (here.sourcePerimeter < pParam.weff) {
            msgs.push(cfmt(
                "Warning: Ps = %g is less than W.",
                &[here.sourcePerimeter],
            ));
        }
    }

    if (pParam.noff < 0.1) {
        msgs.push(cfmt("Warning: Noff = %g is too small.", &[pParam.noff]));
    }
    if (pParam.noff > 4.0) {
        msgs.push(cfmt("Warning: Noff = %g is too large.", &[pParam.noff]));
    }

    if (pParam.voffcv < -0.5) {
        msgs.push(cfmt("Warning: Voffcv = %g is too small.", &[pParam.voffcv]));
    }
    if (pParam.voffcv > 0.5) {
        msgs.push(cfmt("Warning: Voffcv = %g is too large.", &[pParam.voffcv]));
    }

    if (model.ijth < 0.0) {
        msgs.push(cfmt("Fatal: Ijth = %g cannot be negative.", &[model.ijth]));
        Fatal_Flag = 1;
    }

    if (pParam.clc < 0.0) {
        msgs.push(cfmt("Fatal: Clc = %g is negative.", &[pParam.clc]));
        Fatal_Flag = 1;
    }

    if (pParam.moin < 5.0) {
        msgs.push(cfmt("Warning: Moin = %g is too small.", &[pParam.moin]));
    }
    if (pParam.moin > 25.0) {
        msgs.push(cfmt("Warning: Moin = %g is too large.", &[pParam.moin]));
    }

    if (model.capMod == 3.0) {
        if (pParam.acde < 0.4) {
            msgs.push(cfmt("Warning: Acde = %g is too small.", &[pParam.acde]));
        }
        if (pParam.acde > 1.6) {
            msgs.push(cfmt("Warning: Acde = %g is too large.", &[pParam.acde]));
        }
    }

    if (model.paramChk == 1.0) {
        if (pParam.leff <= 5.0e-8) {
            msgs.push(cfmt("Warning: Leff = %g may be too small.", &[pParam.leff]));
        }

        if (pParam.leffCV <= 5.0e-8) {
            msgs.push(cfmt(
                "Warning: Leff for CV = %g may be too small.",
                &[pParam.leffCV],
            ));
        }

        if (pParam.weff <= 1.0e-7) {
            msgs.push(cfmt("Warning: Weff = %g may be too small.", &[pParam.weff]));
        }

        if (pParam.weffCV <= 1.0e-7) {
            msgs.push(cfmt(
                "Warning: Weff for CV = %g may be too small.",
                &[pParam.weffCV],
            ));
        }

        if (pParam.nlx < 0.0) {
            msgs.push(cfmt("Warning: Nlx = %g is negative.", &[pParam.nlx]));
        }
        if (model.tox < 1.0e-9) {
            msgs.push(cfmt("Warning: Tox = %g is less than 10A.", &[model.tox]));
        }

        if (pParam.npeak <= 1.0e15) {
            msgs.push(cfmt("Warning: Nch = %g may be too small.", &[pParam.npeak]));
        } else if (pParam.npeak >= 1.0e21) {
            msgs.push(cfmt("Warning: Nch = %g may be too large.", &[pParam.npeak]));
        }

        if (pParam.nsub <= 1.0e14) {
            msgs.push(cfmt("Warning: Nsub = %g may be too small.", &[pParam.nsub]));
        } else if (pParam.nsub >= 1.0e21) {
            msgs.push(cfmt("Warning: Nsub = %g may be too large.", &[pParam.nsub]));
        }

        if ((pParam.ngate > 0.0) && (pParam.ngate <= 1.0e18)) {
            msgs.push(cfmt(
                "Warning: Ngate = %g is less than 1.E18cm^-3.0",
                &[pParam.ngate],
            ));
        }

        if (pParam.dvt0 < 0.0) {
            msgs.push(cfmt("Warning: Dvt0 = %g is negative.", &[pParam.dvt0]));
        }

        if (fabs(1.0e-6 / (pParam.w0 + pParam.weff)) > 10.0) {
            msgs.push(cfmt("Warning: (W0 + Weff) may be too small.", &[]));
        }

        if (pParam.nfactor < 0.0) {
            msgs.push(cfmt(
                "Warning: Nfactor = %g is negative.",
                &[pParam.nfactor],
            ));
        }
        if (pParam.cdsc < 0.0) {
            msgs.push(cfmt("Warning: Cdsc = %g is negative.", &[pParam.cdsc]));
        }
        if (pParam.cdscd < 0.0) {
            msgs.push(cfmt("Warning: Cdscd = %g is negative.", &[pParam.cdscd]));
        }

        if (pParam.eta0 < 0.0) {
            msgs.push(cfmt("Warning: Eta0 = %g is negative.", &[pParam.eta0]));
        }

        if (fabs(1.0e-6 / (pParam.b1 + pParam.weff)) > 10.0) {
            msgs.push(cfmt("Warning: (B1 + Weff) may be too small.", &[]));
        }

        if (pParam.a2 < 0.01) {
            msgs.push(cfmt(
                "Warning: A2 = %g is too small. Set to 0.01.",
                &[pParam.a2],
            ));
            pParam.a2 = 0.01;
        } else if (pParam.a2 > 1.0) {
            msgs.push(cfmt(
                "Warning: A2 = %g is larger than 1.0 A2 is set to 1.0 and A1 is set to 0.0",
                &[pParam.a2],
            ));
            pParam.a2 = 1.0;
            pParam.a1 = 0.0;
        }

        if (pParam.rdsw < 0.0) {
            msgs.push(cfmt(
                "Warning: Rdsw = %g is negative. Set to zero.",
                &[pParam.rdsw],
            ));
            pParam.rdsw = 0.0;
            pParam.rds0 = 0.0;
        }
        if (pParam.rds0 < 0.0) {
            msgs.push(cfmt(
                "Warning: Rds at current temperature = %g is negative. Set to zero.",
                &[pParam.rds0],
            ));
            pParam.rds0 = 0.0;
        }

        if (pParam.vsattemp < 1.0e3) {
            msgs.push(cfmt(
                "Warning: Vsat at current temperature = %g may be too small.",
                &[pParam.vsattemp],
            ));
        }

        if (pParam.pdibl1 < 0.0) {
            msgs.push(cfmt("Warning: Pdibl1 = %g is negative.", &[pParam.pdibl1]));
        }
        if (pParam.pdibl2 < 0.0) {
            msgs.push(cfmt("Warning: Pdibl2 = %g is negative.", &[pParam.pdibl2]));
        }

        if (model.cgdo < 0.0) {
            msgs.push(cfmt(
                "Warning: cgdo = %g is negative. Set to zero.",
                &[model.cgdo],
            ));
            model.cgdo = 0.0;
        }
        if (model.cgso < 0.0) {
            msgs.push(cfmt(
                "Warning: cgso = %g is negative. Set to zero.",
                &[model.cgso],
            ));
            model.cgso = 0.0;
        }
        if (model.cgbo < 0.0) {
            msgs.push(cfmt(
                "Warning: cgbo = %g is negative. Set to zero.",
                &[model.cgbo],
            ));
            model.cgbo = 0.0;
        }
    }
    Fatal_Flag != 0
}
