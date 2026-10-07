//! BSIM4.6.1 parameter checks (`b4check.c`): fatal errors stop the run (as in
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

    if ((here.rgateMod == 2.0) || (here.rgateMod == 3.0)) {
        if ((here.trnqsMod == 1.0) || (here.acnqsMod == 1.0)) {
            msgs.push(cfmt(
                "Warning: You've selected both Rg and charge deficit NQS; select one only.",
                &[],
            ));
        }
    }

    if (model.toxe <= 0.0) {
        msgs.push(cfmt("Fatal: Toxe = %g is not positive.", &[model.toxe]));
        Fatal_Flag = 1;
    }
    if (model.toxp <= 0.0) {
        msgs.push(cfmt("Fatal: Toxp = %g is not positive.", &[model.toxp]));
        Fatal_Flag = 1;
    }
    if (model.eot <= 0.0) {
        msgs.push(cfmt("Fatal: EOT = %g is not positive.", &[model.eot]));
        Fatal_Flag = 1;
    }
    if (model.epsrgate < 0.0) {
        msgs.push(cfmt(
            "Fatal: Epsrgate = %g is not positive.",
            &[model.epsrgate],
        ));
        Fatal_Flag = 1;
    }
    if (model.epsrsub < 0.0) {
        msgs.push(cfmt(
            "Fatal: Epsrsub = %g is not positive.",
            &[model.epsrsub],
        ));
        Fatal_Flag = 1;
    }
    if (model.easub < 0.0) {
        msgs.push(cfmt("Fatal: Easub = %g is not positive.", &[model.easub]));
        Fatal_Flag = 1;
    }
    if (model.ni0sub <= 0.0) {
        msgs.push(cfmt("Fatal: Easub = %g is not positive.", &[model.ni0sub]));
        Fatal_Flag = 1;
    }

    if (model.toxm <= 0.0) {
        msgs.push(cfmt("Fatal: Toxm = %g is not positive.", &[model.toxm]));
        Fatal_Flag = 1;
    }

    if (model.toxref <= 0.0) {
        msgs.push(cfmt("Fatal: Toxref = %g is not positive.", &[model.toxref]));
        Fatal_Flag = 1;
    }

    if (pParam.lpe0 < -pParam.leff) {
        msgs.push(cfmt("Fatal: Lpe0 = %g is less than -Leff.", &[pParam.lpe0]));
        Fatal_Flag = 1;
    }
    if (model.lintnoi > pParam.leff / 2.0) {
        msgs.push(cfmt(
            "Fatal: Lintnoi = %g is too large - Leff for noise is negative.",
            &[model.lintnoi],
        ));
        Fatal_Flag = 1;
    }
    if (pParam.lpeb < -pParam.leff) {
        msgs.push(cfmt("Fatal: Lpeb = %g is less than -Leff.", &[pParam.lpeb]));
        Fatal_Flag = 1;
    }
    if (pParam.ndep <= 0.0) {
        msgs.push(cfmt("Fatal: Ndep = %g is not positive.", &[pParam.ndep]));
        Fatal_Flag = 1;
    }
    if (pParam.phi <= 0.0) {
        msgs.push(cfmt(
            "Fatal: Phi = %g is not positive. Please check Phin and Ndep",
            &[pParam.phi],
        ));
        msgs.push(cfmt(
            "	   Phin = %g  Ndep = %g ",
            &[pParam.phin, pParam.ndep],
        ));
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
    if (here.u0temp <= 0.0) {
        msgs.push(cfmt(
            "Fatal: u0 at current temperature = %g is not positive.",
            &[here.u0temp],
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

    if (here.vsattemp <= 0.0) {
        msgs.push(cfmt(
            "Fatal: Vsat at current temperature = %g is not positive.",
            &[here.vsattemp],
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

    if (here.nf < 1.0) {
        msgs.push(cfmt(
            "Fatal: Number of finger = %g is smaller than one.",
            &[here.nf],
        ));
        Fatal_Flag = 1;
    }

    if ((here.sa > 0.0)
        && (here.sb > 0.0)
        && ((here.nf == 1.0) || ((here.nf > 1.0) && (here.sd > 0.0))))
    {
        if (model.saref <= 0.0) {
            msgs.push(cfmt("Fatal: SAref = %g is not positive.", &[model.saref]));
            Fatal_Flag = 1;
        }
        if (model.sbref <= 0.0) {
            msgs.push(cfmt("Fatal: SBref = %g is not positive.", &[model.sbref]));
            Fatal_Flag = 1;
        }
    }

    if ((here.l + model.xl) <= model.xgl) {
        msgs.push(cfmt(
            "Fatal: The parameter xgl must be smaller than Ldrawn+XL.",
            &[],
        ));
        Fatal_Flag = 1;
    }
    if (here.ngcon < 1.0) {
        msgs.push(cfmt(
            "Fatal: The parameter ngcon cannot be smaller than one.",
            &[],
        ));
        Fatal_Flag = 1;
    }
    if ((here.ngcon != 1.0) && (here.ngcon != 2.0)) {
        here.ngcon = 1.0;

        msgs.push(cfmt(
            "Warning: Ngcon must be equal to one or two; reset to 1.0.",
            &[],
        ));
    }

    if (model.gbmin < 1.0e-20) {
        msgs.push(cfmt("Warning: Gbmin = %g is too small.", &[model.gbmin]));
    }

    if (pParam.fprout < 0.0) {
        msgs.push(cfmt("Fatal: fprout = %g is negative.", &[pParam.fprout]));
        Fatal_Flag = 1;
    }
    if (pParam.pdits < 0.0) {
        msgs.push(cfmt("Fatal: pdits = %g is negative.", &[pParam.pdits]));
        Fatal_Flag = 1;
    }
    if (model.pditsl < 0.0) {
        msgs.push(cfmt("Fatal: pditsl = %g is negative.", &[model.pditsl]));
        Fatal_Flag = 1;
    }

    if truth(model.igbMod) {
        if (pParam.nigbinv <= 0.0) {
            msgs.push(cfmt(
                "Fatal: nigbinv = %g is non-positive.",
                &[pParam.nigbinv],
            ));
            Fatal_Flag = 1;
        }
        if (pParam.nigbacc <= 0.0) {
            msgs.push(cfmt(
                "Fatal: nigbacc = %g is non-positive.",
                &[pParam.nigbacc],
            ));
            Fatal_Flag = 1;
        }
    }
    if truth(model.igcMod) {
        if (pParam.nigc <= 0.0) {
            msgs.push(cfmt("Fatal: nigc = %g is non-positive.", &[pParam.nigc]));
            Fatal_Flag = 1;
        }
        if (pParam.poxedge <= 0.0) {
            msgs.push(cfmt(
                "Fatal: poxedge = %g is non-positive.",
                &[pParam.poxedge],
            ));
            Fatal_Flag = 1;
        }
        if (pParam.pigcd <= 0.0) {
            msgs.push(cfmt("Fatal: pigcd = %g is non-positive.", &[pParam.pigcd]));
            Fatal_Flag = 1;
        }
    }

    if (pParam.clc < 0.0) {
        msgs.push(cfmt("Fatal: Clc = %g is negative.", &[pParam.clc]));
        Fatal_Flag = 1;
    }

    if (pParam.ckappas < 0.02) {
        msgs.push(cfmt(
            "Warning: ckappas = %g is too small.",
            &[pParam.ckappas],
        ));
        pParam.ckappas = 0.02;
    }
    if (pParam.ckappad < 0.02) {
        msgs.push(cfmt(
            "Warning: ckappad = %g is too small.",
            &[pParam.ckappad],
        ));
        pParam.ckappad = 0.02;
    }

    if (model.vtss < 0.0) {
        msgs.push(cfmt("Fatal: Vtss = %g is negative.", &[model.vtss]));
        Fatal_Flag = 1;
    }
    if (model.vtsd < 0.0) {
        msgs.push(cfmt("Fatal: Vtsd = %g is negative.", &[model.vtsd]));
        Fatal_Flag = 1;
    }
    if (model.vtssws < 0.0) {
        msgs.push(cfmt("Fatal: Vtssws = %g is negative.", &[model.vtssws]));
        Fatal_Flag = 1;
    }
    if (model.vtsswd < 0.0) {
        msgs.push(cfmt("Fatal: Vtsswd = %g is negative.", &[model.vtsswd]));
        Fatal_Flag = 1;
    }
    if (model.vtsswgs < 0.0) {
        msgs.push(cfmt("Fatal: Vtsswgs = %g is negative.", &[model.vtsswgs]));
        Fatal_Flag = 1;
    }
    if (model.vtsswgd < 0.0) {
        msgs.push(cfmt("Fatal: Vtsswgd = %g is negative.", &[model.vtsswgd]));
        Fatal_Flag = 1;
    }

    if (model.paramChk == 1.0) {
        if (pParam.leff <= 1.0e-9) {
            msgs.push(cfmt(
                "Warning: Leff = %g <= 1.0e-9.0 Recommended Leff >= 1.0e-8 ",
                &[pParam.leff],
            ));
        }

        if (pParam.leffCV <= 1.0e-9) {
            msgs.push(cfmt(
                "Warning: Leff for CV = %g <= 1.0e-9.0 Recommended LeffCV >=1.0e-8 ",
                &[pParam.leffCV],
            ));
        }

        if (pParam.weff <= 1.0e-9) {
            msgs.push(cfmt(
                "Warning: Weff = %g <= 1.0e-9.0 Recommended Weff >=1.0e-7 ",
                &[pParam.weff],
            ));
        }

        if (pParam.weffCV <= 1.0e-9) {
            msgs.push(cfmt(
                "Warning: Weff for CV = %g <= 1.0e-9.0 Recommended WeffCV >= 1.0e-7 ",
                &[pParam.weffCV],
            ));
        }

        if (model.toxe < 1.0e-10) {
            msgs.push(cfmt(
                "Warning: Toxe = %g is less than 1A. Recommended Toxe >= 5A",
                &[model.toxe],
            ));
        }
        if (model.toxp < 1.0e-10) {
            msgs.push(cfmt(
                "Warning: Toxp = %g is less than 1A. Recommended Toxp >= 5A",
                &[model.toxp],
            ));
        }
        if (model.toxm < 1.0e-10) {
            msgs.push(cfmt(
                "Warning: Toxm = %g is less than 1A. Recommended Toxm >= 5A",
                &[model.toxm],
            ));
        }

        if (pParam.ndep <= 1.0e12) {
            msgs.push(cfmt("Warning: Ndep = %g may be too small.", &[pParam.ndep]));
        } else if (pParam.ndep >= 1.0e21) {
            msgs.push(cfmt("Warning: Ndep = %g may be too large.", &[pParam.ndep]));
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

        if (fabs(1.0e-8 / (pParam.w0 + pParam.weff)) > 10.0) {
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

        if (here.eta0 < 0.0) {
            msgs.push(cfmt("Warning: Eta0 = %g is negative.", &[here.eta0]));
        }

        if (fabs(1.0e-8 / (pParam.b1 + pParam.weff)) > 10.0) {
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

        if (pParam.prwg < 0.0) {
            msgs.push(cfmt(
                "Warning: Prwg = %g is negative. Set to zero.",
                &[pParam.prwg],
            ));
            pParam.prwg = 0.0;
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

        if (pParam.rdswmin < 0.0) {
            msgs.push(cfmt(
                "Warning: Rdswmin at current temperature = %g is negative. Set to zero.",
                &[pParam.rdswmin],
            ));
            pParam.rdswmin = 0.0;
        }

        if (pParam.pscbe2 <= 0.0) {
            msgs.push(cfmt(
                "Warning: Pscbe2 = %g is not positive.",
                &[pParam.pscbe2],
            ));
        }

        if (pParam.vsattemp < 1.0e3) {
            msgs.push(cfmt(
                "Warning: Vsat at current temperature = %g may be too small.",
                &[pParam.vsattemp],
            ));
        }

        if ((model.lambdaGiven) && (pParam.lambda > 0.0)) {
            if (pParam.lambda > 1.0e-9) {
                msgs.push(cfmt(
                    "Warning: Lambda = %g may be too large.",
                    &[pParam.lambda],
                ));
            }
        }

        if ((model.vtlGiven) && (pParam.vtl > 0.0)) {
            if (pParam.vtl < 6.0e4) {
                msgs.push(cfmt(
                    "Warning: Thermal velocity vtl = %g may be too small.",
                    &[pParam.vtl],
                ));
            }

            if (pParam.xn < 3.0) {
                msgs.push(cfmt(
                    "Warning: back scattering coeff xn = %g is too small. Reset to 3.0 ",
                    &[pParam.xn],
                ));
                pParam.xn = 3.0;
            }

            if (model.lc < 0.0) {
                msgs.push(cfmt(
                    "Warning: back scattering coeff lc = %g is too small. Reset to 0.0",
                    &[model.lc],
                ));
                pParam.lc = 0.0;
            }
        }

        if (pParam.pdibl1 < 0.0) {
            msgs.push(cfmt("Warning: Pdibl1 = %g is negative.", &[pParam.pdibl1]));
        }
        if (pParam.pdibl2 < 0.0) {
            msgs.push(cfmt("Warning: Pdibl2 = %g is negative.", &[pParam.pdibl2]));
        }

        if ((here.sa > 0.0)
            && (here.sb > 0.0)
            && ((here.nf == 1.0) || ((here.nf > 1.0) && (here.sd > 0.0))))
        {
            if (model.lodk2 <= 0.0) {
                msgs.push(cfmt("Warning: LODK2 = %g is not positive.", &[model.lodk2]));
            }
            if (model.lodeta0 <= 0.0) {
                msgs.push(cfmt(
                    "Warning: LODETA0 = %g is not positive.",
                    &[model.lodeta0],
                ));
            }
        }

        if (here.rgateMod == 1.0) {
            if (model.rshg <= 0.0) {
                msgs.push(cfmt(
                    "Warning: rshg should be positive for rgateMod = 1.0",
                    &[],
                ));
            }
        } else if (here.rgateMod == 2.0) {
            if (model.rshg <= 0.0) {
                msgs.push(cfmt("Warning: rshg <= 0.0 for rgateMod = 2.0", &[]));
            } else if (pParam.xrcrg1 <= 0.0) {
                msgs.push(cfmt("Warning: xrcrg1 <= 0.0 for rgateMod = 2.0", &[]));
            }
        }
        if (here.rgateMod == 3.0) {
            if (model.rshg <= 0.0) {
                msgs.push(cfmt(
                    "Warning: rshg should be positive for rgateMod = 3.0",
                    &[],
                ));
            } else if (pParam.xrcrg1 <= 0.0) {
                msgs.push(cfmt(
                    "Warning: xrcrg1 should be positive for rgateMod = 3.0",
                    &[],
                ));
            }
        }

        if (pParam.moin < 5.0) {
            msgs.push(cfmt("Warning: Moin = %g is too small.", &[pParam.moin]));
        }
        if (pParam.moin > 25.0) {
            msgs.push(cfmt("Warning: Moin = %g is too large.", &[pParam.moin]));
        }
        if (model.capMod == 2.0) {
            if (pParam.acde < 0.1) {
                msgs.push(cfmt("Warning: Acde = %g is too small.", &[pParam.acde]));
            }
            if (pParam.acde > 1.6) {
                msgs.push(cfmt("Warning: Acde = %g is too large.", &[pParam.acde]));
            }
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
        if (model.tnoiMod == 1.0) {
            if (model.tnoia < 0.0) {
                msgs.push(cfmt(
                    "Warning: tnoia = %g is negative. Set to zero.",
                    &[model.tnoia],
                ));
                model.tnoia = 0.0;
            }
            if (model.tnoib < 0.0) {
                msgs.push(cfmt(
                    "Warning: tnoib = %g is negative. Set to zero.",
                    &[model.tnoib],
                ));
                model.tnoib = 0.0;
            }

            if (model.rnoia < 0.0) {
                msgs.push(cfmt(
                    "Warning: rnoia = %g is negative. Set to zero.",
                    &[model.rnoia],
                ));
                model.rnoia = 0.0;
            }
            if (model.rnoib < 0.0) {
                msgs.push(cfmt(
                    "Warning: rnoib = %g is negative. Set to zero.",
                    &[model.rnoib],
                ));
                model.rnoib = 0.0;
            }
        }

        if (model.SjctEmissionCoeff < 0.0) {
            msgs.push(cfmt(
                "Warning: Njs = %g is negative.",
                &[model.SjctEmissionCoeff],
            ));
        }
        if (model.DjctEmissionCoeff < 0.0) {
            msgs.push(cfmt(
                "Warning: Njd = %g is negative.",
                &[model.DjctEmissionCoeff],
            ));
        }

        if (model.njtsstemp < 0.0) {
            msgs.push(cfmt(
                "Warning: Njts = %g is negative at temperature = %g.",
                &[model.njtsstemp, model.vtm / 8.617087e-5],
            ));
        }
        if (model.njtsswstemp < 0.0) {
            msgs.push(cfmt(
                "Warning: Njtssw = %g is negative at temperature = %g.",
                &[model.njtsswstemp, model.vtm / 8.617087e-5],
            ));
        }
        if (model.njtsswgstemp < 0.0) {
            msgs.push(cfmt(
                "Warning: Njtsswg = %g is negative at temperature = %g.",
                &[model.njtsswgstemp, model.vtm / 8.617087e-5],
            ));
        }

        if (model.njtsdGiven && model.njtsdtemp < 0.0) {
            msgs.push(cfmt(
                "Warning: Njtsd = %g is negative at temperature = %g.",
                &[model.njtsdtemp, model.vtm / 8.617087e-5],
            ));
        }
        if (model.njtsswdGiven && model.njtsswdtemp < 0.0) {
            msgs.push(cfmt(
                "Warning: Njtsswd = %g is negative at temperature = %g.",
                &[model.njtsswdtemp, model.vtm / 8.617087e-5],
            ));
        }
        if (model.njtsswgdGiven && model.njtsswgdtemp < 0.0) {
            msgs.push(cfmt(
                "Warning: Njtsswgd = %g is negative at temperature = %g.",
                &[model.njtsswgdtemp, model.vtm / 8.617087e-5],
            ));
        }

        if (model.ntnoi < 0.0) {
            msgs.push(cfmt(
                "Warning: ntnoi = %g is negative. Set to zero.",
                &[model.ntnoi],
            ));
            model.ntnoi = 0.0;
        }

        if (model.SbulkJctBotGradingCoeff >= 0.99) {
            msgs.push(cfmt(
                "Warning: MJS = %g is too big. Set to 0.99.",
                &[model.SbulkJctBotGradingCoeff],
            ));
            model.SbulkJctBotGradingCoeff = 0.99;
        }
        if (model.SbulkJctSideGradingCoeff >= 0.99) {
            msgs.push(cfmt(
                "Warning: MJSWS = %g is too big. Set to 0.99.",
                &[model.SbulkJctSideGradingCoeff],
            ));
            model.SbulkJctSideGradingCoeff = 0.99;
        }
        if (model.SbulkJctGateSideGradingCoeff >= 0.99) {
            msgs.push(cfmt(
                "Warning: MJSWGS = %g is too big. Set to 0.99.",
                &[model.SbulkJctGateSideGradingCoeff],
            ));
            model.SbulkJctGateSideGradingCoeff = 0.99;
        }

        if (model.DbulkJctBotGradingCoeff >= 0.99) {
            msgs.push(cfmt(
                "Warning: MJD = %g is too big. Set to 0.99.",
                &[model.DbulkJctBotGradingCoeff],
            ));
            model.DbulkJctBotGradingCoeff = 0.99;
        }
        if (model.DbulkJctSideGradingCoeff >= 0.99) {
            msgs.push(cfmt(
                "Warning: MJSWD = %g is too big. Set to 0.99.",
                &[model.DbulkJctSideGradingCoeff],
            ));
            model.DbulkJctSideGradingCoeff = 0.99;
        }
        if (model.DbulkJctGateSideGradingCoeff >= 0.99) {
            msgs.push(cfmt(
                "Warning: MJSWGD = %g is too big. Set to 0.99.",
                &[model.DbulkJctGateSideGradingCoeff],
            ));
            model.DbulkJctGateSideGradingCoeff = 0.99;
        }
        if (model.wpemod == 1.0) {
            if (model.scref <= 0.0) {
                msgs.push(cfmt(
                    "Warning: SCREF = %g is not positive. Set to 1e-6.0",
                    &[model.scref],
                ));
                model.scref = 1.0e-6;
            }
            if (here.sca < 0.0) {
                msgs.push(cfmt(
                    "Warning: SCA = %g is negative. Set to 0.0.",
                    &[here.sca],
                ));
                here.sca = 0.0;
            }
            if (here.scb < 0.0) {
                msgs.push(cfmt(
                    "Warning: SCB = %g is negative. Set to 0.0.",
                    &[here.scb],
                ));
                here.scb = 0.0;
            }
            if (here.scc < 0.0) {
                msgs.push(cfmt(
                    "Warning: SCC = %g is negative. Set to 0.0.",
                    &[here.scc],
                ));
                here.scc = 0.0;
            }
            if (here.sc < 0.0) {
                msgs.push(cfmt(
                    "Warning: SC = %g is negative. Set to 0.0.",
                    &[here.sc],
                ));
                here.sc = 0.0;
            }
        }
    }
    Fatal_Flag != 0
}
