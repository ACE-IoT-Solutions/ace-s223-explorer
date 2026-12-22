import test from 'node:test';
import assert from 'node:assert/strict';
import {LayerChangeTracker} from '../src/lib/layer-change-tracker';
import type {LayerManifest} from '../../contracts/artifacts-generated';
const layer=(id:string,label='Supply temperature',pending=false):LayerManifest=>({id,label:id,pending,consumed:[{iri:'property-one',label,role:'reading'}],implementation:[],addedContext:[],diagnostics:[],coverage:{supported:1,total:1,required:[],missing:[]}});
test('partial updates keep unopened consumer baselines and a full edit reports every changed use',()=>{
 const tracker=new LayerChangeTracker();tracker.record([layer('hmi'),layer('brick'),layer('simulation'),layer('control')],{},0);
 tracker.record([layer('hmi','Renamed'),layer('control','',true),layer('brick','',true)],{},1);
 let changes=tracker.record([layer('hmi','Renamed'),layer('brick','Renamed'),layer('simulation','Renamed'),layer('control','Renamed')],{},1);
 assert.equal(Object.keys(changes).length,4);assert.match(changes.control!,/Supply temperature renamed to Renamed/);
 changes=tracker.record([layer('hmi','Renamed'),layer('control','Renamed')],{},1);
 assert.equal(Object.keys(changes).length,4,'opening a completed view does not clear the edit');
 tracker.dismiss();assert.deepEqual(tracker.changes,{});
});
test('native output changes are detected even with identical resource counts; a new edit replaces the previous summary',()=>{
 const tracker=new LayerChangeTracker(),all=[layer('hmi'),layer('brick'),layer('simulation'),layer('control')];
 tracker.record(all,{hmi:'a',brick:'a',simulation:'a',control:'a'},0);
 let changes=tracker.record(all,{hmi:'b',brick:'b',simulation:'b',control:'b'},1);assert.equal(Object.keys(changes).length,4);
 changes=tracker.record(all,{hmi:'b',brick:'b',simulation:'c',control:'c'},2);
 assert.deepEqual(Object.keys(changes).sort(),['control','simulation']);
});
test('initial complete summary establishes baselines without inventing an edit',()=>{
 const tracker=new LayerChangeTracker();tracker.record([layer('hmi'),layer('control','',true)],{},0);
 assert.deepEqual(tracker.record([layer('hmi'),layer('control')],{hmi:'first',control:'first'},0),{});
 assert.equal(tracker.record([layer('rdf','Renamed')],{},1).rdf,undefined);
});
