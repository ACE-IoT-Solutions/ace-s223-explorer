import test from 'node:test';
import assert from 'node:assert/strict';
import {readLearningReturn} from '../src/lib/learning-navigation';
test('learning return locations use displayed lesson numbers and preserve lab steps',()=>{
 assert.deepEqual(readLearningReturn('learn/lesson-10'),{href:'#learn/lesson-10',label:'Back to lesson 9'});
 assert.deepEqual(readLearningReturn('learn/lab/lab-move-supply-observation/step-2'),{href:'#learn/lab/lab-move-supply-observation/step-2',label:'Back to lab · step 2'});
 for(const invalid of ['https://example.test','javascript:alert(1)','learn/lesson-99',null])assert.equal(readLearningReturn(invalid),null);
});
