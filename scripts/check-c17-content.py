#!/usr/bin/env python3
"""Reproducible content checks; browser and human lab acceptance are separate."""
import json
import re
from pathlib import Path

ROOT=Path(__file__).resolve().parents[1]
OUT=ROOT/'verification/sixth-pass'
lessons=json.loads((ROOT/'web/src/data/lessons-v2.json').read_text())
labs=json.loads((ROOT/'web/src/data/labs-v2.json').read_text())
body=next(lesson for lesson in lessons if lesson['id']=='lesson-8')['sections']
sentences=[sentence for section in body for paragraph in section['body'] for sentence in re.split(r'(?<=[.!?])\s+',paragraph) if sentence]
pattern=r"\b(?:not|no|never|without|cannot|can't|don't|doesn't|isn't|aren't|won't)\b"
negative=sum(bool(re.search(pattern,sentence,re.I)) for sentence in sentences)
before=json.loads((OUT/'c17-tone-before.json').read_text())
after={'scope':before['scope'],'regex':pattern,'sentences':len(sentences),'negative':negative,'fraction':negative/len(sentences),'baselineFraction':before['negative']/before['sentences'],'humanStyleApproval':False}
assert after['fraction']<after['baselineFraction']
lab_text=' '.join(step for lab in labs for step in lab['steps'])
for stale in ['**Generated**','APAR point series JSON','APAR parameters JSON','Mapped building view','Pinned ontology profile','k real']:
    assert stale not in lab_text,stale
project=json.loads((ROOT/'examples/apar-instrumented-ahu.json').read_text())
props={value['id']:value for value in project['properties']}
assert 'deadband' not in props['supply-temp']
assert props['supply-temp-setpoint']['deadband']=='sat-deadband'
for lesson in lessons:
    for section in lesson['sections']:
        for text in section['body']:
            assert 'general Guideline 36 designation' not in text
            assert 'The query below' not in text
(OUT/'c17-tone-after.json').write_text(json.dumps(after,indent=2)+'\n')
print(f'Lesson 8 sentence measure: {before["negative"]}/{before["sentences"]} → {negative}/{len(sentences)}; stale lab labels and setpoint deadband checks pass. Human acceptance remains separate.')
