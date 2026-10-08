def fix(fname, pairs):
    p=OUT+'/'+fname
    s=open(p).read()
    for a,b in pairs:
        if a not in s: sys.exit('fix target missing in %s: %s'%(fname,a[:120]))
        s=s.replace(a,b)
    open(p,'w').write(s)
fix('eval.rs',[
 ('    HSMHVbinningParam * pParam = & here.pParam;\n',''),
 ('    HSMHVmodelMKSParam * modelMKS = & model.modelMKS;\n',''),
 ('    HSMHVhereMKSParam * hereMKS = & here.hereMKS;\n',''),
 ('Vgsz * Vgsz_dVbs / TMF2)','Vgsz * Vgsz_dVbs / (Vgsz * Vgsz + 4.0e-6).sqrt())'),
 ('truth(finite (T1))','T1.is_finite()'),
])
fix('setup.rs',[('if strcmp (model.version, "1.21") != 0.0 {','if false {'),('model.version = "1.21";','')])
fix('load.rs',[
 ('limval = DEVfetlim (','limval = crate::devices::junction::fetlim('),
 ('limval = DEVlimvds (','limval = crate::devices::junction::limvds('),
 ('limval = - DEVlimvds (','limval = - crate::devices::junction::limvds('),
 ('vbs = DEVpnjlim (vbs, ck.st.s[0][here.s_vbs], CONSTvt0, model.vcrit, & Check1);','(vbs, Check1) = pnj(vbs, ck.st.s[0][here.s_vbs], CONSTvt0, model.vcrit);'),
 ('vsbs = DEVpnjlim (vsbs, ck.st.s[0][here.s_vsbs], CONSTvt0, model.vcrit, & Check2);','(vsbs, Check2) = pnj(vsbs, ck.st.s[0][here.s_vsbs], CONSTvt0, model.vcrit);'),
 ('vbd = DEVpnjlim (vbd, ck.st.s[0][here.s_vbd], CONSTvt0, model.vcrit, & Check1);','(vbd, Check1) = pnj(vbd, ck.st.s[0][here.s_vbd], CONSTvt0, model.vcrit);'),
 ('vdbd = DEVpnjlim (vdbd, ck.st.s[0][here.s_vdbd], CONSTvt0, model.vcrit, & Check2);','(vdbd, Check2) = pnj(vdbd, ck.st.s[0][here.s_vdbd], CONSTvt0, model.vcrit);'),
 ('ShowPhysVals (here, model, isFirst, vds_pre, vgs, vbs, vgd, vbd, vgb);',''),
 ('ShowPhysVals (here, model, isFirst, vds, vgs, vbs, vgd, vbd, vgb);',''),
 ('    ag0 = ag0v;','    ag0 = ck.integ.map(|i| i.ag[0]).unwrap_or(0.0);'),
])
import re as _re
p=OUT+'/load.rs'; s=open(p).read()
s=_re.sub(r'if truth\(error = NIintegrate \(ckt, & geq, & ceq, 0\.0, (here\.s_\w+)\)\) \{\n\s*return; // C2RS: return \(error\)\n\s*\}', r'ck.integrate(\1);', s)
s=s.replace('let mat = &mut *ck.mat;','')
s=s.replace('    let mut x = [0.0f64; XDIM];','    let mut x = [0.0f64; XDIM];\n    let mut isFirst: f64 = 0.0;')
open(p,'w').write(s)
# pnjlim adapter
p=OUT+'/load.rs'; s=open(p).read()
s+='''
fn pnj(vnew: f64, vold: f64, vt: f64, vcrit: f64) -> (f64, f64) {
    let (v, lim) = crate::devices::junction::pnjlim(vnew, vold, vt, vcrit);
    (v, if lim { 1.0 } else { 0.0 })
}
'''
open(p,'w').write(s)
p=OUT+'/acld.rs'; s=open(p).read(); s=s.replace('use super::defs::*;','use super::defs::*;\nuse crate::devices::bsim_common::*;'); open(p,'w').write(s)
# temp locals
p=OUT+'/temp.rs'; s=open(p).read()
locs=open(HERE+'/temp_locals.txt').read().split()
s=s.replace('//DECLS\n','\n'.join('    let mut %s: f64 = 0.0;'%n for n in locs)+'\n    let mut i: f64 = 0.0;\n    let small: f64 = 1.0e-50;\n    let dlt_rd23: f64 = 1.0e-6 / C_m2cm;\n')
open(p,'w').write(s)

def refix(fname, pairs):
    p=OUT+'/'+fname
    s=open(p).read()
    for a,b in pairs: s=_re.sub(a,b,s)
    open(p,'w').write(s)
for f in ['eval.rs','load.rs','acld.rs','temp.rs']:
    refix(f,[(r'here\.tempNode < 0\.0','here.tempNode == 0'),
             (r'here\.subNode >= 0\.0','here.sub_given'),
             (r'(here\.\w*Node(?:Prime)?)\s*(>|<|>=|<=|==|!=)\s*(0\.0|1\.0)\b',r'(\1 as f64) \2 \3'),
             (r'= (here\.(?:subNode|tempNode));',r'= \1 as f64;'),
             (r'ck\.noncon \+= 1\.0;','ck.noncon += 1;'),
             (r'noncon_old = ck\.noncon;','noncon_old = ck.noncon as f64;'),
             (r'ck\.noncon != noncon_old','ck.noncon as f64 != noncon_old'),
             (r'ck\.CKTdeltaOld \[1\]','1.0'),(r'ck\.CKTchgtol','ck.p.chgtol'),
             (r'\n[^\n]*namarr[^\n]*',''),(r'\n[^\n]*SPfrontEnd[^\n]*',''),
             (r'(model\.\w+_Given)',r'(\1 as i32 as f64)'),
    ])
refix('eval.rs',[(r'\n    let mut C_cm2m: f64 = 0\.0;',''),(r'\n\s*C_cm2m = 1\.0e-2;','')])
refix('load.rs',[(r'let mut i: f64 = 0\.0;','let mut i: usize = 0;'),
                 (r'(// store small signal parameters\n\s*)if false \{',r'\1if true { // (always kept for .ac)'),
                 (r'(\n\s*// \.\.\. finally stamp matrix)',r'\n    let mat = &mut *ck.mat;\1')])
