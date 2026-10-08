p=OUT+'/defs.rs'
s=open(p).read()
arrs=[]
for k in ['d','dP','g','gP','s','sP','bP','b','db','sb','t','qi','qb']:
    arrs.append('    pub ydc_%s: [f64; XDIM],'%k)
    arrs.append('    pub ydyn_%s: [f64; XDIM],'%k)
s=s.replace('pub struct Inst {\n','pub struct Inst {\n'+'\n'.join(arrs)+'\n',1)
s=s.replace('#![allow(non_snake_case, dead_code, clippy::all)]\n','#![allow(non_snake_case, dead_code, clippy::all)]\n\n/// Number of local nodes of the load/small-signal stamps (hsmhvld.c).\npub const XDIM: usize = 14;\n',1)
open(p,'w').write(s)

s=open(OUT+'/defs.rs').read()
s=s.replace('pub struct Inst {\n','pub struct Inst {\n    pub name_s: String,\n    pub sub_given: bool,\n',1)
s+='''
impl Inst {
    pub fn name_str(&self) -> &str {
        &self.name_s
    }
}
'''
open(OUT+'/defs.rs','w').write(s)
