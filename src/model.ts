export type Kind = 'text'|'markdown'|'checklist'|'code'|'link';
export type View = 'all'|'today'|'pinned'|'archive'|'trash';
export type Note = {id:string; title:string; body:string; kind:Kind; tags:string[]; pinned:boolean; archived:boolean; deleted:boolean; due:string; created:string; updated:string; color:string};
export type Workspace = {version:1; notes:Note[]; theme:'dark'|'light'|'system'; lang:'en'|'es'};
export const empty:Workspace={version:1,notes:[],theme:'system',lang:'en'};
export function newNote(kind:Kind='text',body=''):Note { const now=new Date().toISOString(); return {id:crypto.randomUUID(),title:'',body,kind,tags:[],pinned:false,archived:false,deleted:false,due:'',created:now,updated:now,color:''}; }
export function localDay(d=new Date()){ return [d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-'); }
export function filterNotes(notes:Note[],view:View,query='',tag='',day=localDay()):Note[]{
 const q=query.trim().toLocaleLowerCase();
 return notes.filter(n=> (view==='trash'?n.deleted:!n.deleted&&(view==='archive'?n.archived:!n.archived&&(view==='pinned'?n.pinned:view==='today'?!!n.due&&n.due<=day:true)))&&(!tag||n.tags.includes(tag))&&(!q||[n.title,n.body,...n.tags].join(' ').toLocaleLowerCase().includes(q))).sort((a,b)=>Number(b.pinned)-Number(a.pinned)||b.updated.localeCompare(a.updated));
}
export function normalizeTags(s:string){return [...new Set(s.split(',').map(t=>t.trim()).filter(Boolean))].slice(0,30);}
export function toggleTask(body:string,index:number){return body.split('\n').map((line,i)=>i===index?line.replace(/^(\s*[-*] \[)([ xX])(\])/,(_,a,b,c)=>a+(b===' '?'x':' ')+c):line).join('\n');}
export function validWorkspace(x:unknown):x is Workspace{
 if(!x||typeof x!=='object')return false;
 const w=x as Workspace;
 return w.version===1&&['dark','light','system'].includes(w.theme)&&['en','es'].includes(w.lang)&&Array.isArray(w.notes)&&new Set(w.notes.map(n=>n?.id)).size===w.notes.length&&w.notes.every(n=>n&&typeof n==='object'&&['id','title','body','due','created','updated','color'].every(k=>typeof n[k as keyof Note]==='string')&&['pinned','archived','deleted'].every(k=>typeof n[k as keyof Note]==='boolean')&&['text','markdown','checklist','code','link'].includes(n.kind)&&Array.isArray(n.tags)&&n.tags.every(t=>typeof t==='string'));
}