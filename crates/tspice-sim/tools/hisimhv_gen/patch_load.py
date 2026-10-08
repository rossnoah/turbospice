# loop counters
lb=lb.replace('i = 0.0;','i = 0;').replace('i += 1.0;','i += 1;')
lb=re.sub(r'if HSMHVevaluate \(([^)]*)\) == HiSIM_ERROR \{\n\s*return; // C2RS: return \(HiSIM_ERROR\)\n\s*\}',
          'super::eval::evaluate(ivdse, ivgse, ivbse, ivds, ivgs, ivbs, vbs_jct, vbd_jct, vsubs, deltemp, here, model, pParam, modelMKS, hereMKS, ck)?;', lb)
