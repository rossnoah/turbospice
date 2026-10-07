import json, glob, os
F = lambda n: json.load(open(f'_fragments/{n}.json'))
ex = F('expressions'); wf = F('waveform_functions')
spec = {
 "meta": {
  "title": "LTspice 26.1.1 netlist dialect and simulator specification (machine-readable)",
  "generated_from": ["LTspice Help", "LTspice assistant reference", "re/docs/spec/changelog-notes.md", "oracle runs"],
  "companion_docs": ["lexical.md","elements.md","models.md","dot-commands.md","options.md","expressions.md","analysis-semantics.md","waveform-and-gui-features.md","open-questions.md","changelog-notes.md"],
  "conventions": "null default = undocumented; 'uncertain': true marks items to verify empirically (see open-questions.md)"
 },
 "lexical": ex["lexical"],
 "elements": F('elements'),
 "dot_commands": F('dot_commands'),
 "options": F('options'),
 "functions": ex["functions"],
 "operators": ex["operators"],
 "special_variables": ex["special_variables"],
 "waveform_viewer": wf,
 "model_types": F('models'),
}
json.dump(spec, open('spec-machine.json','w'), indent=1, ensure_ascii=False)
print({k: (len(v) if isinstance(v,(list,dict)) else v) for k,v in spec.items()})
