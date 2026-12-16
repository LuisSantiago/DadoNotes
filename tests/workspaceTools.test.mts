import {test} from 'node:test';import assert from 'node:assert/strict';import {moveNotes,mergeWorkspace,subsetWorkspace} from '../src/workspaceTools.ts';
const w={version:3 as const,theme:'system' as const,lang:'en' as const,folders:[{id:'a',name:'A',parentId:''},{id:'b',name:'B',parentId:'a'}],notes:[{id:'n',title:'Note',body:'',html:'<p></p>',folderId:'b',tags:[],pinned:false,archived:false,deleted:false,due:'',created:'',updated:'',color:''}]};
test('moves to root',()=>assert.equal(moveNotes(w,['n'],'').notes[0].folderId,''));
test('subset retains ancestors',()=>assert.equal(subsetWorkspace(w,'selected','',['n']).folders.length,2));
test('imports nested folders without overwriting',()=>{const x=mergeWorkspace(w,w,'a');assert.equal(x.notes.length,2);assert.notEqual(x.notes[1].id,'n');assert.equal(x.folders.find(f=>f.id===x.notes[1].folderId)?.name,'B');});
