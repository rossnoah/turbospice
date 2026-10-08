//! BSIMSOI 3.2 parameter checks (`b3soicheck.c`): fatal errors stop the run
//! and warnings are collected.
//!
//! Translated from the Berkeley BSIMSOI 3.2 reference source
//! (`b3soicheck.c`, release 02/24/04; Copyright 1990 Regents of the
//! University of California, all rights reserved). See the module
//! documentation of [`super`] for the terms of use.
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
    let mut Fatal_Flag: f64 = 0.0;

    if pParam.nlx < -pParam.leff {
        msgs.push(cfmt("Fatal: Nlx = %g is less than -Leff.", &[pParam.nlx]));
        Fatal_Flag = 1.0;
    }

    if model.tox <= 0.0 {
        msgs.push(cfmt("Fatal: Tox = %g is not positive.", &[model.tox]));
        Fatal_Flag = 1.0;
    }

    if model.toxm <= 0.0 {
        msgs.push(cfmt("Fatal: Toxm = %g is not positive.", &[model.toxm]));
        Fatal_Flag = 1.0;
    }
    // v3.2

    // v2.2.3
    if model.tox - model.dtoxcv <= 0.0 {
        msgs.push(cfmt(
            "Fatal: Tox - dtoxcv = %g is not positive.",
            &[model.tox - model.dtoxcv],
        ));
        Fatal_Flag = 1.0;
    }

    if model.tbox <= 0.0 {
        msgs.push(cfmt("Fatal: Tbox = %g is not positive.", &[model.tbox]));
        Fatal_Flag = 1.0;
    }

    if pParam.npeak <= 0.0 {
        msgs.push(cfmt("Fatal: Nch = %g is not positive.", &[pParam.npeak]));
        Fatal_Flag = 1.0;
    }
    if pParam.ngate < 0.0 {
        msgs.push(cfmt(
            "Fatal: Ngate = %g Ngate is not positive.",
            &[pParam.ngate],
        ));
        Fatal_Flag = 1.0;
    }
    if pParam.ngate > 1.0e25 {
        msgs.push(cfmt("Fatal: Ngate = %g Ngate is too high", &[pParam.ngate]));
        Fatal_Flag = 1.0;
    }

    if pParam.dvt1 < 0.0 {
        msgs.push(cfmt("Fatal: Dvt1 = %g is negative.", &[pParam.dvt1]));
        Fatal_Flag = 1.0;
    }
    if pParam.dvt1w < 0.0 {
        msgs.push(cfmt("Fatal: Dvt1w = %g is negative.", &[pParam.dvt1w]));
        Fatal_Flag = 1.0;
    }
    if pParam.w0 == -pParam.weff {
        msgs.push(cfmt("Fatal: (W0 + Weff) = 0 cauing divided-by-zero.", &[]));
        Fatal_Flag = 1.0;
    }

    if pParam.dsub < 0.0 {
        msgs.push(cfmt("Fatal: Dsub = %g is negative.", &[pParam.dsub]));
        Fatal_Flag = 1.0;
    }
    if pParam.b1 == -pParam.weff {
        msgs.push(cfmt("Fatal: (B1 + Weff) = 0 causing divided-by-zero.", &[]));
        Fatal_Flag = 1.0;
    }
    if pParam.u0temp <= 0.0 {
        msgs.push(cfmt(
            "Fatal: u0 at current temperature = %g is not positive.",
            &[pParam.u0temp],
        ));
        Fatal_Flag = 1.0;
    }
    // Check delta parameter
    if pParam.delta < 0.0 {
        msgs.push(cfmt(
            "Fatal: Delta = %g is less than zero.",
            &[pParam.delta],
        ));
        Fatal_Flag = 1.0;
    }

    if pParam.vsattemp <= 0.0 {
        msgs.push(cfmt(
            "Fatal: Vsat at current temperature = %g is not positive.",
            &[pParam.vsattemp],
        ));
        Fatal_Flag = 1.0;
    }
    // Check Rout parameters
    if pParam.pclm <= 0.0 {
        msgs.push(cfmt("Fatal: Pclm = %g is not positive.", &[pParam.pclm]));
        Fatal_Flag = 1.0;
    }

    if pParam.drout < 0.0 {
        msgs.push(cfmt("Fatal: Drout = %g is negative.", &[pParam.drout]));
        Fatal_Flag = 1.0;
    }
    if model.unitLengthGateSidewallJctCap > 0.0 {
        if here.drainPerimeter < pParam.weff {
            msgs.push(cfmt(
                "Warning: Pd = %g is less than W.",
                &[here.drainPerimeter],
            ));
            here.drainPerimeter = pParam.weff;
        }
        if here.sourcePerimeter < pParam.weff {
            msgs.push(cfmt(
                "Warning: Ps = %g is less than W.",
                &[here.sourcePerimeter],
            ));
            here.sourcePerimeter = pParam.weff;
        }
    }
    // Check capacitance parameters
    if pParam.clc < 0.0 {
        msgs.push(cfmt("Fatal: Clc = %g is negative.", &[pParam.clc]));
        Fatal_Flag = 1.0;
    }

    // v3.2
    if pParam.noff < 0.1 {
        msgs.push(cfmt("Warning: Noff = %g is too small.", &[pParam.noff]));
    }
    if pParam.noff > 4.0 {
        msgs.push(cfmt("Warning: Noff = %g is too large.", &[pParam.noff]));
    }

    // v2.2.3
    if pParam.moin < 5.0 {
        msgs.push(cfmt("Warning: Moin = %g is too small.", &[pParam.moin]));
    }
    if pParam.moin > 25.0 {
        msgs.push(cfmt("Warning: Moin = %g is too large.", &[pParam.moin]));
    }

    // v3.0
    if model.moinFD < 5.0 {
        msgs.push(cfmt("Warning: MoinFD = %g is too small.", &[model.moinFD]));
    }

    if model.capMod == 3.0 {
        if pParam.acde < 0.1 {
            msgs.push(cfmt("Warning: Acde = %g is too small.", &[pParam.acde]));
        }
        if pParam.acde > 1.6 {
            msgs.push(cfmt("Warning: Acde = %g is too large.", &[pParam.acde]));
        }
    }
    // v2.2.3
    if model.paramChk == 1.0 {
        // Check L and W parameters
        if pParam.leff <= 5.0e-8 {
            msgs.push(cfmt("Warning: Leff = %g may be too small.", &[pParam.leff]));
        }
        if pParam.leffCV <= 5.0e-8 {
            msgs.push(cfmt(
                "Warning: Leff for CV = %g may be too small.",
                &[pParam.leffCV],
            ));
        }
        if pParam.weff <= 1.0e-7 {
            msgs.push(cfmt("Warning: Weff = %g may be too small.", &[pParam.weff]));
        }
        if pParam.weffCV <= 1.0e-7 {
            msgs.push(cfmt(
                "Warning: Weff for CV = %g may be too small.",
                &[pParam.weffCV],
            ));
        }
        // Check threshold voltage parameters
        if pParam.nlx < 0.0 {
            msgs.push(cfmt("Warning: Nlx = %g is negative.", &[pParam.nlx]));
        }
        if model.tox < 1.0e-9 {
            msgs.push(cfmt("Warning: Tox = %g is less than 10A.", &[model.tox]));
        }

        if pParam.npeak <= 1.0e15 {
            msgs.push(cfmt("Warning: Nch = %g may be too small.", &[pParam.npeak]));
        } else if pParam.npeak >= 1.0e21 {
            msgs.push(cfmt("Warning: Nch = %g may be too large.", &[pParam.npeak]));
        }

        if fabs(pParam.nsub) >= 1.0e21 {
            msgs.push(cfmt("Warning: Nsub = %g may be too large.", &[pParam.nsub]));
        }

        if pParam.ngate > 0.0 && pParam.ngate <= 1.0e18 {
            msgs.push(cfmt(
                "Warning: Ngate = %g is less than 1.E18cm^-3.",
                &[pParam.ngate],
            ));
        }
        if pParam.dvt0 < 0.0 {
            msgs.push(cfmt("Warning: Dvt0 = %g is negative.", &[pParam.dvt0]));
        }
        if fabs(1.0e-6 / (pParam.w0 + pParam.weff)) > 10.0 {
            msgs.push(cfmt("Warning: (W0 + Weff) may be too small.", &[]));
        }

        // Check subthreshold parameters
        if pParam.nfactor < 0.0 {
            msgs.push(cfmt(
                "Warning: Nfactor = %g is negative.",
                &[pParam.nfactor],
            ));
        }
        if pParam.cdsc < 0.0 {
            msgs.push(cfmt("Warning: Cdsc = %g is negative.", &[pParam.cdsc]));
        }
        if pParam.cdscd < 0.0 {
            msgs.push(cfmt("Warning: Cdscd = %g is negative.", &[pParam.cdscd]));
        }
        // Check DIBL parameters
        if pParam.eta0 < 0.0 {
            msgs.push(cfmt("Warning: Eta0 = %g is negative.", &[pParam.eta0]));
        }
        // Check Abulk parameters
        if fabs(1.0e-6 / (pParam.b1 + pParam.weff)) > 10.0 {
            msgs.push(cfmt("Warning: (B1 + Weff) may be too small.", &[]));
        }

        // Check Saturation parameters
        if pParam.a2 < 0.01 {
            msgs.push(cfmt(
                "Warning: A2 = %g is too small. Set to 0.01.",
                &[pParam.a2],
            ));
            pParam.a2 = 0.01;
        } else if pParam.a2 > 1.0 {
            msgs.push(cfmt(
                "Warning: A2 = %g is larger than 1. A2 is set to 1 and A1 is set to 0.",
                &[pParam.a2],
            ));
            pParam.a2 = 1.0;
            pParam.a1 = 0.0;
        }

        if pParam.rdsw < 0.0 {
            msgs.push(cfmt(
                "Warning: Rdsw = %g is negative. Set to zero.",
                &[pParam.rdsw],
            ));
            pParam.rdsw = 0.0;
            pParam.rds0 = 0.0;
        } else if pParam.rds0 > 0.0 && pParam.rds0 < 0.001 {
            msgs.push(cfmt(
                "Warning: Rds at current temperature = %g is less than 0.001 ohm. Set to zero.",
                &[pParam.rds0],
            ));
            pParam.rds0 = 0.0;
        }
        if pParam.vsattemp < 1.0e3 {
            msgs.push(cfmt(
                "Warning: Vsat at current temperature = %g may be too small.",
                &[pParam.vsattemp],
            ));
        }

        if pParam.pdibl1 < 0.0 {
            msgs.push(cfmt("Warning: Pdibl1 = %g is negative.", &[pParam.pdibl1]));
        }
        if pParam.pdibl2 < 0.0 {
            msgs.push(cfmt("Warning: Pdibl2 = %g is negative.", &[pParam.pdibl2]));
        }
        // Check overlap capacitance parameters
        if model.cgdo < 0.0 {
            msgs.push(cfmt(
                "Warning: cgdo = %g is negative. Set to zero.",
                &[model.cgdo],
            ));
            model.cgdo = 0.0;
        }
        if model.cgso < 0.0 {
            msgs.push(cfmt(
                "Warning: cgso = %g is negative. Set to zero.",
                &[model.cgso],
            ));
            model.cgso = 0.0;
        }
        if model.cgeo < 0.0 {
            msgs.push(cfmt(
                "Warning: cgeo = %g is negative. Set to zero.",
                &[model.cgeo],
            ));
            model.cgeo = 0.0;
        }

        if model.ntun < 0.0 {
            msgs.push(cfmt("Warning: Ntun = %g is negative.", &[model.ntun]));
        }

        if model.ndiode < 0.0 {
            msgs.push(cfmt("Warning: Ndiode = %g is negative.", &[model.ndiode]));
        }

        if model.isbjt < 0.0 {
            msgs.push(cfmt("Warning: Isbjt = %g is negative.", &[model.isbjt]));
        }

        if model.isdif < 0.0 {
            msgs.push(cfmt("Warning: Isdif = %g is negative.", &[model.isdif]));
        }

        if model.isrec < 0.0 {
            msgs.push(cfmt("Warning: Isrec = %g is negative.", &[model.isrec]));
        }

        if model.istun < 0.0 {
            msgs.push(cfmt("Warning: Istun = %g is negative.", &[model.istun]));
        }

        if model.tt < 0.0 {
            msgs.push(cfmt("Warning: Tt = %g is negative.", &[model.tt]));
        }

        if model.csdmin < 0.0 {
            msgs.push(cfmt("Warning: Csdmin = %g is negative.", &[model.csdmin]));
        }

        if model.csdesw < 0.0 {
            msgs.push(cfmt("Warning: Csdesw = %g is negative.", &[model.csdesw]));
        }

        if model.asd < 0.0 {
            msgs.push(cfmt(
                "Warning: Asd = %g should be within (0, 1).",
                &[model.asd],
            ));
        }

        if model.rth0 < 0.0 {
            msgs.push(cfmt("Warning: Rth0 = %g is negative.", &[model.rth0]));
        }

        if model.cth0 < 0.0 {
            msgs.push(cfmt("Warning: Cth0 = %g is negative.", &[model.cth0]));
        }

        if model.rbody < 0.0 {
            msgs.push(cfmt("Warning: Rbody = %g is negative.", &[model.rbody]));
        }

        if model.rbsh < 0.0 {
            msgs.push(cfmt("Warning: Rbsh = %g is negative.", &[model.rbsh]));
        }

        // v3.0
        if pParam.nigc <= 0.0 {
            msgs.push(cfmt("Fatal: nigc = %g is non-positive.", &[pParam.nigc]));
            Fatal_Flag = 1.0;
        }
        if pParam.poxedge <= 0.0 {
            msgs.push(cfmt(
                "Fatal: poxedge = %g is non-positive.",
                &[pParam.poxedge],
            ));
            Fatal_Flag = 1.0;
        }
        if pParam.pigcd <= 0.0 {
            msgs.push(cfmt("Fatal: pigcd = %g is non-positive.", &[pParam.pigcd]));
            Fatal_Flag = 1.0;
        }

        // v2.2 release
        if model.wth0 < 0.0 {
            msgs.push(cfmt("Warning:  Wth0 = %g is negative.", &[model.wth0]));
        }
        if model.rhalo < 0.0 {
            msgs.push(cfmt("Warning:  Rhalo = %g is negative.", &[model.rhalo]));
        }
        if model.ntox < 0.0 {
            msgs.push(cfmt("Warning:  Ntox = %g is negative.", &[model.ntox]));
        }
        if model.toxref < 0.0 {
            msgs.push(cfmt("Warning:  Toxref = %g is negative.", &[model.toxref]));
            Fatal_Flag = 1.0;
        }
        if model.ebg < 0.0 {
            msgs.push(cfmt("Warning:  Ebg = %g is negative.", &[model.ebg]));
        }
        if model.vevb < 0.0 {
            msgs.push(cfmt("Warning:  Vevb = %g is negative.", &[model.vevb]));
        }
        if pParam.alphaGB1 < 0.0 {
            msgs.push(cfmt(
                "Warning:  AlphaGB1 = %g is negative.",
                &[pParam.alphaGB1],
            ));
        }
        if pParam.betaGB1 < 0.0 {
            msgs.push(cfmt(
                "Warning:  BetaGB1 = %g is negative.",
                &[pParam.betaGB1],
            ));
        }
        if model.vgb1 < 0.0 {
            msgs.push(cfmt("Warning:  Vgb1 = %g is negative.", &[model.vgb1]));
        }
        if model.vecb < 0.0 {
            msgs.push(cfmt("Warning:  Vecb = %g is negative.", &[model.vecb]));
        }
        if pParam.alphaGB2 < 0.0 {
            msgs.push(cfmt(
                "Warning:  AlphaGB2 = %g is negative.",
                &[pParam.alphaGB2],
            ));
        }
        if pParam.betaGB2 < 0.0 {
            msgs.push(cfmt(
                "Warning:  BetaGB2 = %g is negative.",
                &[pParam.betaGB2],
            ));
        }
        if model.vgb2 < 0.0 {
            msgs.push(cfmt("Warning:  Vgb2 = %g is negative.", &[model.vgb2]));
        }
        if model.toxqm <= 0.0 {
            msgs.push(cfmt("Fatal: Toxqm = %g is not positive.", &[model.toxqm]));
            Fatal_Flag = 1.0;
        }
        if model.voxh < 0.0 {
            msgs.push(cfmt("Warning:  Voxh = %g is negative.", &[model.voxh]));
        }
        if model.deltavox <= 0.0 {
            msgs.push(cfmt(
                "Fatal: Deltavox = %g is not positive.",
                &[model.deltavox],
            ));
        }

        // v2.0 release
        if model.k1w1 < 0.0 {
            msgs.push(cfmt("Warning:  K1w1 = %g is negative.", &[model.k1w1]));
        }
        if model.k1w2 < 0.0 {
            msgs.push(cfmt("Warning:  K1w2 = %g is negative.", &[model.k1w2]));
        }
        if model.ketas < 0.0 {
            msgs.push(cfmt("Warning:  Ketas = %g is negative.", &[model.ketas]));
        }
        if model.dwbc < 0.0 {
            msgs.push(cfmt("Warning:  Dwbc = %g is negative.", &[model.dwbc]));
        }
        if model.beta0 < 0.0 {
            msgs.push(cfmt("Warning:  Beta0 = %g is negative.", &[model.beta0]));
        }
        if model.beta1 < 0.0 {
            msgs.push(cfmt("Warning:  Beta1 = %g is negative.", &[model.beta1]));
        }
        if model.beta2 < 0.0 {
            msgs.push(cfmt("Warning:  Beta2 = %g is negative.", &[model.beta2]));
        }
        if model.tii < 0.0 {
            msgs.push(cfmt("Warning:  Tii = %g is negative.", &[model.tii]));
        }
        if model.lii < 0.0 {
            msgs.push(cfmt("Warning:  Lii = %g is negative.", &[model.lii]));
        }
        if model.sii1 < 0.0 {
            msgs.push(cfmt("Warning:  Sii1 = %g is negative.", &[model.sii1]));
        }
        if model.sii2 < 0.0 {
            msgs.push(cfmt("Warning:  Sii2 = %g is negative.", &[model.sii1]));
        }
        if model.siid < 0.0 {
            msgs.push(cfmt("Warning:  Siid = %g is negative.", &[model.siid]));
        }
        if model.fbjtii < 0.0 {
            msgs.push(cfmt("Warning:  fbjtii = %g is negative.", &[model.fbjtii]));
        }
        if model.vrec0 < 0.0 {
            msgs.push(cfmt("Warning:  Vrec0 = %g is negative.", &[model.vrec0]));
        }
        if model.vtun0 < 0.0 {
            msgs.push(cfmt("Warning:  Vtun0 = %g is negative.", &[model.vtun0]));
        }
        if model.nbjt < 0.0 {
            msgs.push(cfmt("Warning:  Nbjt = %g is negative.", &[model.nbjt]));
        }
        if model.aely < 0.0 {
            msgs.push(cfmt("Warning:  Aely = %g is negative.", &[model.aely]));
        }
        if model.ahli < 0.0 {
            msgs.push(cfmt("Warning:  Ahli = %g is negative.", &[model.ahli]));
        }
        if model.rbody < 0.0 {
            msgs.push(cfmt("Warning:  Rbody = %g is negative.", &[model.rbody]));
        }
        if model.rbsh < 0.0 {
            msgs.push(cfmt("Warning:  Rbsh = %g is negative.", &[model.rbsh]));
        }
        if pParam.ntrecf < 0.0 {
            msgs.push(cfmt("Warning:  Ntrecf = %g is negative.", &[pParam.ntrecf]));
        }
        if pParam.ntrecr < 0.0 {
            msgs.push(cfmt("Warning:  Ntrecr = %g is negative.", &[pParam.ntrecr]));
        }

        // v3.0 bug fix
        //
        // if (model->B3SOIndif < 0.0)
        // {   fprintf(fplog, "Warning: NDIF = %g is negative.\n",
        // model->B3SOIndif);
        // printf("Warning:  Ndif = %g is negative.\n", model->B3SOIndif);
        // }
        //

        if model.tcjswg < 0.0 {
            msgs.push(cfmt("Warning:  Tcjswg = %g is negative.", &[model.tcjswg]));
        }
        if model.tpbswg < 0.0 {
            msgs.push(cfmt("Warning:  Tpbswg = %g is negative.", &[model.tpbswg]));
        }
        if model.acde < 0.1 || model.acde > 1.6 {
            msgs.push(cfmt("Warning:  Acde = %g is out of range.", &[model.acde]));
        }
        if model.moin < 5.0 || model.moin > 25.0 {
            msgs.push(cfmt("Warning:  Moin = %g is out of range.", &[model.moin]));
        }
        if model.dlbg < 0.0 {
            msgs.push(cfmt("Warning:  dlbg = %g is negative.", &[model.dlbg]));
        }

        if model.agidl < 0.0 {
            msgs.push(cfmt("Warning:  Agidl = %g is negative.", &[model.agidl]));
        }
        if model.bgidl < 0.0 {
            msgs.push(cfmt("Warning:  Bgidl = %g is negative.", &[model.bgidl]));
        }
        if model.ngidl < 0.0 {
            msgs.push(cfmt("Warning:  Ngidl = %g is negative.", &[model.ngidl]));
        }
        if model.esatii < 0.0 {
            msgs.push(cfmt(
                "Warning: Esatii = %g should be within (0, 1).",
                &[model.esatii],
            ));
        }

        if pParam.xj > model.tsi {
            msgs.push(cfmt(
                "Warning: Xj = %g is thicker than Tsi = %g.",
                &[pParam.xj, model.tsi],
            ));
        }

        if model.capMod < 2.0 {
            msgs.push(cfmt(
                "Warning: Warning: capMod < 2 is not supported by BSIM3SOI.",
                &[],
            ));
        }
    }
    // loop for the parameter check for warning messages
    Fatal_Flag != 0.0
}
