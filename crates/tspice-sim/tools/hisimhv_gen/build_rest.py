HDR_ALLOW='''#![allow(
    non_snake_case,
    non_upper_case_globals,
    dead_code,
    unused_parens,
    unused_assignments,
    unused_variables,
    unused_mut,
    unreachable_code,
    clippy::all
)]
'''
def doc(title, files):
    return '''//! HiSIM_HV 1.2.1 %s (%s).
//!
//! Translated from the HiSIM_HV 1.2.1 source (Hiroshima University & STARC);
//! see the module documentation of [`super`] for the copyright notice and the
//! distribution statement.
''' % (title, files)
# ---------- setup.rs
set_pre=open(D+'/hsmhvset.c',encoding='latin-1').read()
set_pre=re.sub(r'BINNING\((\w+)\)\s*;?', lambda m: 'pParam->HSMHV_{0} = model->HSMHV_{0} + model->HSMHV_l{0} / Lbin + model->HSMHV_w{0} / Wbin + model->HSMHV_p{0} / LWbin ;'.format(m.group(1)), set_pre)
set_pre=re.sub(r'(RANGECHECK|MINCHECK)\s*\([^;]*\)\s*;', '', set_pre)
open(G+'/hv_set_pre.c','w').write(set_pre)
sm=conv(G+'/hv_set_pre.c',64,762)
sb=conv(G+'/hv_set_pre.c',1061,1168)
sk=conv(G+'/hv_set_pre.c',1170,1306)
sb=sb.replace('    pParam = & here.pParam;\n','').replace('    hereMKS = & here.hereMKS;\n','')
s=doc('model/instance setup','`hsmhvset.c`')+HDR_ALLOW+'''
use super::defs::*;
use super::util::*;
use crate::devices::bsim_common::*;

/// Model defaults (`HSMHVsetup`, model part).
pub fn setup_model(model: &mut Model) {
'''+sm+'''}

/// Binning and unit conversion of the instance parameters
/// (`HSMHVsetup`, instance part after the node allocation).
pub fn setup_binning(model: &Model, here: &mut Inst, pParam: &mut Binning, hereMKS: &mut HereMks) {
    let mut LG: f64 = 0.0;
    let mut WG: f64 = 0.0;
    let mut Lgate: f64 = 0.0;
    let mut Wgate: f64 = 0.0;
    let mut Lbin: f64 = 0.0;
    let mut Wbin: f64 = 0.0;
    let mut LWbin: f64 = 0.0;
'''+sb+'''}

/// Unit conversion of the model parameters (`HSMHVsetup`, end).
pub fn setup_mks(model: &mut Model, modelMKS: &mut ModelMks) {
'''+sk+'''}
'''
open(OUT+'/setup.rs','w').write(s)
# ---------- temp.rs
tp=open(D+'/hsmhvtemp.c',encoding='latin-1').read()
te=open(D+'/hsmhvtemp_eval.h',encoding='latin-1').read()
tp=tp.replace('#include "hsmhvtemp_eval.h"',te)
tp=re.sub(r'(RANGECHECK|MINCHECK)\s*\([^;]*\)\s*;','',tp)
open(G+'/hv_temp_pre.c','w').write(tp)
TL=tp.split('\n')
i0=[i for i,l in enumerate(TL) if 'for ( here = model->HSMHVinstances' in l][0]
d=0; st=False
for k in range(i0,len(TL)):
    t=re.sub(r'/\*.*?\*/','',TL[k])
    for c in t:
        if c=='{': d+=1; st=True
        if c=='}': d-=1
    if st and d==0: i1=k; break
mstart=[i for i,l in enumerate(TL) if 'model->HSMHV_vcrit' in l][0]
tm=conv(G+'/hv_temp_pre.c',mstart+1,i0)
ibr=i0
while '{' not in TL[ibr]: ibr+=1
ti=conv(G+'/hv_temp_pre.c',ibr+2,i1)
ti=ti.replace('    pParam = & here.pParam;\n','').replace('    hereMKS = & here.hereMKS;\n','')
ti=re.sub(r'return; // C2RS: return \(E_BADPARM\)','return Err("HiSIM_HV parameter error".to_string());',ti)
dec=conv(D+'/hsmhvtemp.c',57,79,decls=True) if False else ''
s=doc('temperature dependence','`hsmhvtemp.c` with `hsmhvtemp_eval.h`')+HDR_ALLOW+'''
use super::defs::*;
use super::util::*;
use crate::devices::bsim_common::*;

/// Model part of `HSMHVtemp`.
pub fn temp_model(model: &mut Model) {
'''+tm+'''}

/// Instance part of `HSMHVtemp` at the circuit temperature `ckt_temp` (K).
pub fn temp_inst(
    model: &Model,
    modelMKS: &ModelMks,
    here: &mut Inst,
    pParam: &mut Binning,
    hereMKS: &mut HereMks,
    ckt_temp: f64,
) -> Result<(), String> {
//DECLS
'''+ti+'''    Ok(())
}
'''
s=s.replace('(ck.p.temp + CONSTCtoK)','ckt_temp')
open(OUT+'/temp.rs','w').write(s)
# ---------- load.rs
def _re_cc(t):
    return re.sub(r'ChargeComputationNeeded = [^;]*;', 'ChargeComputationNeeded = 1.0; // .ac reads the capacitances of the last load', t, flags=re.S)
LL=open(D+'/hsmhvld.c',encoding='latin-1').read().split('\n')
li=[i for i,l in enumerate(LL) if 'for (here = model->HSMHVinstances' in l][0]
d=0; st=False
for k in range(li,len(LL)):
    t=re.sub(r'/\*.*?\*/','',LL[k]); t=re.sub(r'"[^"]*"','',t)
    for c in t:
        if c=='{': d+=1; st=True
        if c=='}': d-=1
    if st and d==0: le=k; break
lbr=li
while '{' not in LL[lbr]: lbr+=1
lb=conv(D+'/hsmhvld.c',lbr+2,le)
ldec=conv(D+'/hsmhvld.c',170,345,decls=True)
ldec='\n'.join(l for l in ldec.split('\n') if not l.strip().startswith('model =') and 'Param *' not in l and 'HSMHVinstance' not in l and 'HSMHVmodel' not in l)
ldec=re.sub(r'(?m)^(\s*)i = 0\.0;', r'\1i = 0;', _re_cc(ldec))
R=[('truth(ck.CKTmode & MODEINITSMSIG)','false'),('truth(ck.CKTmode & MODEINITTRAN)','false'),
('truth(ck.CKTmode & MODEINITJCT) && !(truth(here.off))','ck.init == InitMode::Junction && here.off == 0.0'),
('(truth(ck.CKTmode & (MODETRAN | MODEAC | MODEDCOP | MODEDCTRANCURVE)) || !(truth(ck.CKTmode & MODEUIC)))','!ck.uic'),
('truth(ck.CKTmode & (MODEINITJCT | MODEINITFIX)) && truth(here.off)','ck.init == InitMode::Junction && here.off != 0.0'),
('!(truth(ck.CKTmode & MODEINITPRED)) && truth(ck.CKTbypass) &&','false &&'),
('truth(ck.CKTmode & MODEINITPRED)','false'),
('here.off == 0.0 || !(truth(ck.CKTmode & MODEINITFIX))','true'),
('truth(ck.CKTmode & MODEDC) && !(truth(ck.CKTmode & MODEINITFIX)) && !(truth(ck.CKTmode & MODEINITJCT))','ck.integ.is_none() && ck.init != InitMode::Junction'),
('C2RS_GOTO!(line755);','// (bypass not included)'),('C2RS_GOTO!(line1000);','// (small-signal state saved below)'),
('ck.CKTtroubleElt = (GENinstance *) here;',''),
('    hereMKS = & here.hereMKS;\n',''),('    pParam = & here.pParam;\n',''),
]
for a,b in R: lb=rep(lb,a,b)
exec(open(HERE+'/patch_load.py').read())
s=doc('DC/transient load','`hsmhvld.c`')+HDR_ALLOW+'''
use super::H;
use super::defs::*;
use super::util::*;
use crate::ctx::{InitMode, LoadCtx};
use crate::devices::bsim_common::*;

// local node numbers of the stamps (hsmhvld.c)
const dNode: usize = 0;
const dNodePrime: usize = 1;
const gNode: usize = 2;
const gNodePrime: usize = 3;
const sNode: usize = 4;
const sNodePrime: usize = 5;
const bNodePrime: usize = 6;
const bNode: usize = 7;
const dbNode: usize = 8;
const sbNode: usize = 9;
const subNode: usize = 10;
const tempNode: usize = 11;
const qiNode: usize = 12;
const qbNode: usize = 13;
const lastNode: usize = 13;
const SPICE_rhs: f64 = 1.0;
const LIM_TOL: f64 = 1.0e0;
const LIM_TOL2: f64 = 1.0e0;
const SHE_MAX_dlt: f64 = 0.1;
const C_RTH_MIN: f64 = 1.0e-4;

/// Load one HiSIM_HV instance.
pub fn load(
    model: &Model,
    modelMKS: &ModelMks,
    here: &mut Inst,
    pParam: &mut Binning,
    hereMKS: &HereMks,
    h: &H,
    ck: &mut LoadCtx,
) -> Result<(), String> {
    let xo = ck.x;
    let mut x = [0.0f64; XDIM];
'''+'\n'.join('    let mut %s_%s = [0.0f64; XDIM];'%(a,b) for a in ('ydc','ydyn') for b in ['d','dP','g','gP','s','sP','bP','b','db','sb','t','qi','qb'])+'\n'+ldec+'\n'+lb+'''    Ok(())
}
'''
open(OUT+'/load.rs','w').write(s)
# ---------- acld.rs
AL=open(D+'/hsmhvacld.c',encoding='latin-1').read().split('\n')
ai=[i for i,l in enumerate(AL) if 'for ( here = model->HSMHVinstances' in l][0]
d=0; st=False
for k in range(ai,len(AL)):
    t=re.sub(r'/\*.*?\*/','',AL[k])
    for c in t:
        if c=='{': d+=1; st=True
        if c=='}': d-=1
    if st and d==0: ae=k; break
ab=conv(D+'/hsmhvacld.c',ai+2,ae)
outl=[]
for l in ab.split('\n'):
    m=re.match(r'^(\s*)(mat|matim)(\[[^\]]+\]) (\+=|-=) (.*);$', l)
    if m:
        ind,arr,idx,op,rhs=m.groups()
        if arr=='mat': l='%smat%s %s %s;'%(ind,idx,op,rhs)
        else: l='%smat%s %s Complex64::new(0.0, %s);'%(ind,idx,op,rhs)
    outl.append(l)
ab='\n'.join(outl)
s=doc('small-signal load','`hsmhvacld.c`')+HDR_ALLOW+'''
use num_complex::Complex64;

use super::H;
use super::defs::*;

const dNode: usize = 0;
const dNodePrime: usize = 1;
const gNode: usize = 2;
const gNodePrime: usize = 3;
const sNode: usize = 4;
const sNodePrime: usize = 5;
const bNodePrime: usize = 6;
const bNode: usize = 7;
const dbNode: usize = 8;
const sbNode: usize = 9;
const subNode: usize = 10;
const tempNode: usize = 11;
const qiNode: usize = 12;
const qbNode: usize = 13;

/// Stamp the small-signal admittances of one instance (from the stamps
/// saved by the last load).
pub fn ac_load(model: &Model, here: &Inst, h: &H, omega: f64, mat: &mut [Complex64]) {
    let mut flg_nqs: f64 = 0.0;
    let mut flg_subNode: f64 = 0.0;
'''+ab+'''}
'''
open(OUT+'/acld.rs','w').write(s)
