// GENERATED from the TSTALLOC list of b4set.c.
use super::Group;

pub const N_dNode: usize = 0;
pub const N_gNodeExt: usize = 1;
pub const N_sNode: usize = 2;
pub const N_bNode: usize = 3;
pub const N_dNodePrime: usize = 4;
pub const N_gNodePrime: usize = 5;
pub const N_gNodeMid: usize = 6;
pub const N_sNodePrime: usize = 7;
pub const N_bNodePrime: usize = 8;
pub const N_dbNode: usize = 9;
pub const N_sbNode: usize = 10;
pub const N_qNode: usize = 11;
pub const NSLOT: usize = 12;
pub const DPbpPtr: usize = 0;
pub const GPbpPtr: usize = 1;
pub const SPbpPtr: usize = 2;
pub const BPdpPtr: usize = 3;
pub const BPgpPtr: usize = 4;
pub const BPspPtr: usize = 5;
pub const BPbpPtr: usize = 6;
pub const DdPtr: usize = 7;
pub const GPgpPtr: usize = 8;
pub const SsPtr: usize = 9;
pub const DPdpPtr: usize = 10;
pub const SPspPtr: usize = 11;
pub const DdpPtr: usize = 12;
pub const GPdpPtr: usize = 13;
pub const GPspPtr: usize = 14;
pub const SspPtr: usize = 15;
pub const DPspPtr: usize = 16;
pub const DPdPtr: usize = 17;
pub const DPgpPtr: usize = 18;
pub const SPgpPtr: usize = 19;
pub const SPsPtr: usize = 20;
pub const SPdpPtr: usize = 21;
pub const QqPtr: usize = 22;
pub const QbpPtr: usize = 23;
pub const QdpPtr: usize = 24;
pub const QspPtr: usize = 25;
pub const QgpPtr: usize = 26;
pub const DPqPtr: usize = 27;
pub const SPqPtr: usize = 28;
pub const GPqPtr: usize = 29;
pub const GEgePtr: usize = 30;
pub const GEgpPtr: usize = 31;
pub const GPgePtr: usize = 32;
pub const GEdpPtr: usize = 33;
pub const GEspPtr: usize = 34;
pub const GEbpPtr: usize = 35;
pub const GMdpPtr: usize = 36;
pub const GMgpPtr: usize = 37;
pub const GMgmPtr: usize = 38;
pub const GMgePtr: usize = 39;
pub const GMspPtr: usize = 40;
pub const GMbpPtr: usize = 41;
pub const DPgmPtr: usize = 42;
pub const GPgmPtr: usize = 43;
pub const GEgmPtr: usize = 44;
pub const SPgmPtr: usize = 45;
pub const BPgmPtr: usize = 46;
pub const DPdbPtr: usize = 47;
pub const SPsbPtr: usize = 48;
pub const DBdpPtr: usize = 49;
pub const DBdbPtr: usize = 50;
pub const DBbpPtr: usize = 51;
pub const DBbPtr: usize = 52;
pub const BPdbPtr: usize = 53;
pub const BPbPtr: usize = 54;
pub const BPsbPtr: usize = 55;
pub const SBspPtr: usize = 56;
pub const SBbpPtr: usize = 57;
pub const SBbPtr: usize = 58;
pub const SBsbPtr: usize = 59;
pub const BdbPtr: usize = 60;
pub const BbpPtr: usize = 61;
pub const BsbPtr: usize = 62;
pub const BbPtr: usize = 63;
pub const DgpPtr: usize = 64;
pub const DspPtr: usize = 65;
pub const DbpPtr: usize = 66;
pub const SdpPtr: usize = 67;
pub const SgpPtr: usize = 68;
pub const SbpPtr: usize = 69;
pub const NPTR: usize = 70;
/// Row slot, column slot and allocation group of each matrix entry.
pub const PTRS: [(usize, usize, Group); NPTR] = [
    (N_dNodePrime, N_bNodePrime, Group::Base),
    (N_gNodePrime, N_bNodePrime, Group::Base),
    (N_sNodePrime, N_bNodePrime, Group::Base),
    (N_bNodePrime, N_dNodePrime, Group::Base),
    (N_bNodePrime, N_gNodePrime, Group::Base),
    (N_bNodePrime, N_sNodePrime, Group::Base),
    (N_bNodePrime, N_bNodePrime, Group::Base),
    (N_dNode, N_dNode, Group::Base),
    (N_gNodePrime, N_gNodePrime, Group::Base),
    (N_sNode, N_sNode, Group::Base),
    (N_dNodePrime, N_dNodePrime, Group::Base),
    (N_sNodePrime, N_sNodePrime, Group::Base),
    (N_dNode, N_dNodePrime, Group::Base),
    (N_gNodePrime, N_dNodePrime, Group::Base),
    (N_gNodePrime, N_sNodePrime, Group::Base),
    (N_sNode, N_sNodePrime, Group::Base),
    (N_dNodePrime, N_sNodePrime, Group::Base),
    (N_dNodePrime, N_dNode, Group::Base),
    (N_dNodePrime, N_gNodePrime, Group::Base),
    (N_sNodePrime, N_gNodePrime, Group::Base),
    (N_sNodePrime, N_sNode, Group::Base),
    (N_sNodePrime, N_dNodePrime, Group::Base),
    (N_qNode, N_qNode, Group::Base),
    (N_qNode, N_bNodePrime, Group::Base),
    (N_qNode, N_dNodePrime, Group::Base),
    (N_qNode, N_sNodePrime, Group::Base),
    (N_qNode, N_gNodePrime, Group::Base),
    (N_dNodePrime, N_qNode, Group::Base),
    (N_sNodePrime, N_qNode, Group::Base),
    (N_gNodePrime, N_qNode, Group::Base),
    (N_gNodeExt, N_gNodeExt, Group::RGate),
    (N_gNodeExt, N_gNodePrime, Group::RGate),
    (N_gNodePrime, N_gNodeExt, Group::RGate),
    (N_gNodeExt, N_dNodePrime, Group::RGate),
    (N_gNodeExt, N_sNodePrime, Group::RGate),
    (N_gNodeExt, N_bNodePrime, Group::RGate),
    (N_gNodeMid, N_dNodePrime, Group::RGate),
    (N_gNodeMid, N_gNodePrime, Group::RGate),
    (N_gNodeMid, N_gNodeMid, Group::RGate),
    (N_gNodeMid, N_gNodeExt, Group::RGate),
    (N_gNodeMid, N_sNodePrime, Group::RGate),
    (N_gNodeMid, N_bNodePrime, Group::RGate),
    (N_dNodePrime, N_gNodeMid, Group::RGate),
    (N_gNodePrime, N_gNodeMid, Group::RGate),
    (N_gNodeExt, N_gNodeMid, Group::RGate),
    (N_sNodePrime, N_gNodeMid, Group::RGate),
    (N_bNodePrime, N_gNodeMid, Group::RGate),
    (N_dNodePrime, N_dbNode, Group::RBody),
    (N_sNodePrime, N_sbNode, Group::RBody),
    (N_dbNode, N_dNodePrime, Group::RBody),
    (N_dbNode, N_dbNode, Group::RBody),
    (N_dbNode, N_bNodePrime, Group::RBody),
    (N_dbNode, N_bNode, Group::RBody),
    (N_bNodePrime, N_dbNode, Group::RBody),
    (N_bNodePrime, N_bNode, Group::RBody),
    (N_bNodePrime, N_sbNode, Group::RBody),
    (N_sbNode, N_sNodePrime, Group::RBody),
    (N_sbNode, N_bNodePrime, Group::RBody),
    (N_sbNode, N_bNode, Group::RBody),
    (N_sbNode, N_sbNode, Group::RBody),
    (N_bNode, N_dbNode, Group::RBody),
    (N_bNode, N_bNodePrime, Group::RBody),
    (N_bNode, N_sbNode, Group::RBody),
    (N_bNode, N_bNode, Group::RBody),
    (N_dNode, N_gNodePrime, Group::Rds),
    (N_dNode, N_sNodePrime, Group::Rds),
    (N_dNode, N_bNodePrime, Group::Rds),
    (N_sNode, N_dNodePrime, Group::Rds),
    (N_sNode, N_gNodePrime, Group::Rds),
    (N_sNode, N_bNodePrime, Group::Rds),
];
