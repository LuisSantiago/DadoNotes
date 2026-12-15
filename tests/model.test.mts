import test from 'node:test';
import assert from 'node:assert/strict';
import {newNote,filterNotes,normalizeTags,toggleTask,validWorkspace,empty} from '../src/model.ts';
test('archive and trash are separate',()=>{const a=newNote(),b={...newNote(),archived:true},c={...newNote(),deleted:true};assert.deepEqual(filterNotes([a,b,c],'all').map(n=>n.id),[a.id]);assert.deepEqual(filterNotes([a,b,c],'archive').map(n=>n.id),[b.id]);assert.deepEqual(filterNotes([a,b,c],'trash').map(n=>n.id),[c.id]);});
test('search, tags, due, and pin order',()=>{const a={...newNote(),title:'Hello',tags:['work'],due:'2026-01-01'},b={...newNote(),body:'Hello',pinned:true,due:'2026-01-02'};assert.equal(filterNotes([a,b],'all','hello')[0].id,b.id);assert.equal(filterNotes([a,b],'all','','work')[0].id,a.id);assert.equal(filterNotes([a,b],'today','','','2026-01-01').length,1);});
test('task toggles preserve other lines',()=>assert.equal(toggleTask('- [ ] First\n- [x] Second',0),'- [x] First\n- [x] Second'));
test('deduplicate tags and validate backups',()=>{assert.deepEqual(normalizeTags('work, work, home'),['work','home']);assert.equal(validWorkspace({...empty,notes:[newNote()]}),true);assert.equal(validWorkspace({...empty,notes:[{}]}),false);});
