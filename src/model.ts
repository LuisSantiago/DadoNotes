import {marked} from 'marked';
export type View='all'|'today'|'pinned'|'archive'|'trash';
export type Folder={id:string;name:string};
export type Note={id:string;title:string;body:string;html:string;folderId:string;tags:string[];pinned:boolean;archived:boolean;deleted:boolean;due:string;created:string;updated:string;color:string};
export type Workspace={version:2;notes:Note[];folders:Folder[];theme:'dark'|'light'|'system';lang:'en'|'es'};
export const empty:Workspace={version:2,notes:[],folders:[],theme:'system',lang:'en'};
export function escapeHtml(s:string){return s.replace(/&/g,'&amp;').replace(/</g,'&lt;').replace(/>/g,'&gt;').replace(/"/g,'&quot;').replace(/'/g,'&#39;');}
export function textHtml(s:string){return s.split('\n').map(l=>'<p>'+escapeHtml(l)+'</p>').join('');}
function legacyHtml(body:string,kind:string){
 if(kind==='code')return '<pre><code>'+escapeHtml(body)+'</code></pre><p></p>';
 if(kind==='checklist'){const rows=body.split('\n');let out='',tasks:string[]=[];const flush=()=>{if(tasks.length){out+='<ul data-type="taskList">'+tasks.join('')+'</ul>';tasks=[];}};for(const row of rows){const m=row.match(/^\s*[-*] \[([ xX])\]\s*(.*)$/);if(m)tasks.push('<li data-type="taskItem" data-checked="'+(m[1]!==' ')+'"><p>'+escapeHtml(m[2])+'</p></li>');else{flush();out+=textHtml(row);}}flush();return out||'<p></p>';}
 if(kind==='markdown')return marked.parse(body,{async:false,gfm:true}) as string;
 return textHtml(body);
}
export function newNote(body='',folderId=''):Note{const now=new Date().toISOString();return {id:crypto.randomUUID(),title:'',body,html:textHtml(body),folderId,tags:[],pinned:false,archived:false,deleted:false,due:'',created:now,updated:now,color:''};}
export function localDay(d=new Date()){return [d.getFullYear(),String(d.getMonth()+1).padStart(2,'0'),String(d.getDate()).padStart(2,'0')].join('-');}
export function filterNotes(notes:Note[],view:View,query='',tag='',day=localDay(),folder=''):Note[]{const q=query.trim().toLocaleLowerCase();return notes.filter(n=>(view==='trash'?n.deleted:!n.deleted&&(view==='archive'?n.archived:!n.archived&&(view==='pinned'?n.pinned:view==='today'?!!n.due&&n.due<=day:true)))&&(!folder||n.folderId===folder)&&(!tag||n.tags.includes(tag))&&(!q||[n.title,n.body,...n.tags].join(' ').toLocaleLowerCase().includes(q))).sort((a,b)=>Number(b.pinned)-Number(a.pinned)||b.updated.localeCompare(a.updated));}
export function normalizeTags(s:string){return [...new Set(s.split(',').map(t=>t.trim()).filter(Boolean))].slice(0,30);}
export function normalizeWorkspace(x:unknown):Workspace{
 if(!x||typeof x!=='object')throw new Error('Invalid workspace');
 const w=x as Record<string,unknown>;
 if((w.version!==1&&w.version!==2)||!['dark','light','system'].includes(String(w.theme))||!['en','es'].includes(String(w.lang))||!Array.isArray(w.notes))throw new Error('Invalid workspace version or settings');
 const folders:Folder[]=w.version===1?[]:(Array.isArray(w.folders)?w.folders.map(f=>{if(!f||typeof f.id!=='string'||!f.id||typeof f.name!=='string'||!f.name.trim())throw new Error('Invalid folder');return {id:f.id,name:f.name};}):(()=>{throw new Error('Invalid folders');})());
 if(new Set(folders.map(f=>f.id)).size!==folders.length)throw new Error('Duplicate folder ID');
 const ids=new Set(folders.map(f=>f.id));
 const notes:Note[]=w.notes.map(n=>{
  if(!n||typeof n!=='object'||!['id','title','body','due','created','updated','color'].every(k=>typeof n[k]==='string')||!n.id||!['pinned','archived','deleted'].every(k=>typeof n[k]==='boolean')||!Array.isArray(n.tags)||!n.tags.every((t:unknown)=>typeof t==='string'))throw new Error('Invalid note');
  if(w.version===2&&(typeof n.html!=='string'||typeof n.folderId!=='string'||(n.folderId&&!ids.has(n.folderId))))throw new Error('Invalid note document or folder');
  if(w.version===1&&!['text','markdown','checklist','code','link'].includes(n.kind))throw new Error('Invalid legacy note');
  const {kind,...rest}=n;return {...rest,html:w.version===1?legacyHtml(n.body,kind):n.html,folderId:w.version===1?'':n.folderId} as Note;
 });
 if(new Set(notes.map(n=>n.id)).size!==notes.length)throw new Error('Duplicate note ID');
 return {version:2,notes,folders,theme:w.theme as Workspace['theme'],lang:w.lang as Workspace['lang']};
}
export function validWorkspace(x:unknown):boolean{try{normalizeWorkspace(x);return true;}catch{return false;}}
export function deleteFolder(w:Workspace,id:string):Workspace{return {...w,folders:w.folders.filter(f=>f.id!==id),notes:w.notes.map(n=>n.folderId===id?{...n,folderId:''}:n)};}
