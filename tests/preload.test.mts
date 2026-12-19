import assert from 'node:assert/strict';
import test from 'node:test';
import {PRELOAD_KEY,readPreloadPreference,shouldOpenBackgroundUpdate,startupCheckPolicy,writePreloadPreference} from '../src/preloadContent.ts';

test('welcome is on by default and remembers when it is hidden',()=>{
 const values=new Map<string,string>();
 const store={getItem:(key:string)=>values.get(key)??null,setItem:(key:string,value:string)=>{values.set(key,value);}};
 assert.equal(readPreloadPreference(store),true);
 writePreloadPreference(store,false);
 assert.equal(values.get(PRELOAD_KEY),'false');
 assert.equal(readPreloadPreference(store),false);
 assert.equal(readPreloadPreference({getItem(){throw Error('Storage disabled');}}),true);
});

test('visible startup uses the shared 1.5–2-second window; hidden startup checks in the background',()=>{
 assert.deepEqual(startupCheckPolicy(true),{minDuration:1500,timeout:2000,mayOpenUpdate:false});
 assert.deepEqual(startupCheckPolicy(false),{minDuration:0,timeout:6500,mayOpenUpdate:true});
});

test('late results cannot reopen a dismissed update dialog or replace an open one',()=>{
 assert.equal(shouldOpenBackgroundUpdate(false,false,'available',false),false);
 assert.equal(shouldOpenBackgroundUpdate(true,true,'available',false),false);
 assert.equal(shouldOpenBackgroundUpdate(true,false,'available',true),false);
 assert.equal(shouldOpenBackgroundUpdate(true,false,'error',false),false);
 assert.equal(shouldOpenBackgroundUpdate(true,false,'available',false),true);
});
