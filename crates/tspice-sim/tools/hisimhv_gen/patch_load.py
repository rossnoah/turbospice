# loop counters
lb=re.sub(r'(?m)^(\s*)i = 0\.0;', r'\1i = 0;', lb)
lb=re.sub(r'(?m)^(\s*)i \+= 1\.0;', r'\1i += 1;', lb)
lb=re.sub(r'if HSMHVevaluate \(([^)]*)\) == HiSIM_ERROR \{\n\s*return; // C2RS: return \(HiSIM_ERROR\)\n\s*\}',
          'super::eval::evaluate(ivdse, ivgse, ivbse, ivds, ivgs, ivbs, vbs_jct, vbd_jct, vsubs, deltemp, here, model, pParam, modelMKS, hereMKS, ck)?;', lb)
