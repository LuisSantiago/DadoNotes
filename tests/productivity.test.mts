import test from 'node:test';
import assert from 'node:assert/strict';
import {newNote} from '../src/model.ts';
import {sortNotes,checkpoint,template,noteStats,productivity} from '../src/productivity.ts';
test('sorting preserves pinned entries and puts undated notes last',()=>{
 const a={...newNote(),title:'Z',pinned:true},b={...newNote(),title:'B',due:'2026-01-02'},c={...newNote(),title:'A'};
 assert.deepEqual(sortNotes([b,c,a],'title','en').map(n=>n.id),[a.id,c.id,b.id]);
 assert.deepEqual(sortNotes([b,c,a],'due','en').map(n=>n.id),[a.id,b.id,c.id]);
});
test('checkpoint guards duplicate, large and frequent snapshots and caps history',()=>{
 let n={...newNote('hello'),title:'Hello'};
 n.history=checkpoint(n,true,new Date('2026-01-01T00:00:00Z'));
 assert.equal(n.history.length,1);assert.equal(checkpoint(n,true).length,1);
 for(let i=0;i<7;i++){n={...n,html:'<p>'+i+'</p>'};n.history=checkpoint(n,true);}
 assert.equal(n.history.length,5);assert.equal(checkpoint({...n,html:'x'.repeat(70000)},true).length,5);
});
test('all supported languages have usable templates and task counters',()=>{
 for(const lang of Object.keys(productivity) as (keyof typeof productivity)[])for(let i=0;i<3;i++){const t=template(i,lang);assert.ok(t.title);assert.ok(t.html.includes('data-checked="false"'));}
 const n={...newNote('two words'),html:'<li data-checked="true"></li><li data-checked="false"></li>'};
 assert.deepEqual(noteStats(n),{words:2,done:1,tasks:2});
});
