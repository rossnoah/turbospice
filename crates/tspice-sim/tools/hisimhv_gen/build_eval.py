# eval: inline includes, convert, patch gotos and modes
L=open(D+'/hsmhveval.c',encoding='latin-1').read().split('\n')
te=open(D+'/hsmhvtemp_eval.h',encoding='latin-1').read()
qo=open(D+'/hsmhveval_qover.h',encoding='latin-1').read()
out=[]
for l in L:
    if '#include "hsmhvtemp_eval.h"' in l: out.append(te)
    elif '#include "hsmhveval_qover.h"' in l: out.append(qo)
    else: out.append(l)
full='\n'.join(out)
open(G+'/hv_eval_full.c','w').write(full)
FL=full.split('\n')
a=[i for i,l in enumerate(FL) if l.startswith('int HSMHVevaluate')][0]
while FL[a].strip()!='{': a+=1
b=[i for i,l in enumerate(FL) if 'return ( HiSIM_OK )' in l][-1]
body=conv(G+'/hv_eval_full.c', a+2, b+1, decls=True)
BL=body.split('\n')
gotos=[i for i,l in enumerate(BL) if 'C2RS_GOTO!' in l]
labels={l.split('LABEL ')[1].rstrip(':'):i for i,l in enumerate(BL) if '// LABEL' in l}
ins=[]; decl=[]
for k,g in enumerate(gotos):
    name=BL[g].split('(')[1].split(')')[0]
    flag='skip_%d'%k
    BL[g]=BL[g].replace('C2RS_GOTO!(%s);'%name,'%s = true; // goto %s'%(flag,name))
    j=g+1
    while BL[j]!='    }': j+=1
    ins.append((j+1,'    if !%s {'%flag)); ins.append((labels[name],'    } // %s'%flag)); decl.append('    let mut %s = false;'%flag)
ins.sort(key=lambda x:(x[0], 0 if x[1].strip().startswith('}') else 1), reverse=True)
for idx,txt in ins: BL.insert(idx,txt)
last=max(i for i,l in enumerate(BL) if l.startswith('    let mut '))
for dl in reversed(decl): BL.insert(last+1,dl)
body='\n'.join(BL)
for x,y in [('truth(ck.CKTmode & MODETRAN)','ck.integ.is_some()'),('truth(ck.CKTmode & MODEINITTRAN)','false'),
            ('truth(ck.CKTmode & (MODEDCOP | MODEINITSMSIG))','ck.integ.is_none()')]:
    body=rep(body,x,y)
# local struct pointer setup lines
for x in ['    pParam = & here.pParam;\n','    modelMKS = & model.modelMKS;\n','    hereMKS = & here.hereMKS;\n']:
    body=body.replace(x,'')
body=re.sub(r'return; // C2RS: return \(HiSIM_ERROR\)','return Err(format!("{}: HiSIM_HV evaluation error", here.name_str()));',body)
body=body.replace('return; // C2RS: return (HiSIM_OK)','Ok(())')
hdr='''//! HiSIM_HV 1.2.1 model evaluation (`hsmhveval.c` with `hsmhvtemp_eval.h`
//! and `hsmhveval_qover.h` inlined).
//!
//! Translated from the HiSIM_HV 1.2.1 source (Hiroshima University & STARC);
//! see the module documentation of [`super`] for the copyright notice and the
//! distribution statement.
#![allow(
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

use super::defs::*;
use super::util::*;
use crate::ctx::LoadCtx;
use crate::devices::bsim_common::*;

/// `HSMHVevaluate`: currents, charges and their derivatives of one
/// instance at the given (inner and external) branch voltages.
pub fn evaluate(
    mut Vdse: f64,
    mut Vgse: f64,
    mut Vbse: f64,
    mut Vds: f64,
    mut Vgs: f64,
    mut Vbs: f64,
    mut vbs_jct: f64,
    mut vbd_jct: f64,
    mut Vsubs: f64,
    mut deltemp: f64,
    here: &mut Inst,
    model: &Model,
    pParam: &mut Binning,
    modelMKS: &ModelMks,
    hereMKS: &HereMks,
    ck: &mut LoadCtx,
) -> Result<(), String> {
'''
open(OUT+'/eval.rs','w').write(hdr+body+'\n}\n')
