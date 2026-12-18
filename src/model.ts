import {marked} from 'marked';
import type {Language} from './i18n';
const languageCodes=['en','es','pt','fr','de','zh','hi','ar','ru','ja','id','bn'];
export type View='all'|'today'|'pinned'|'archive'|'trash'|'favorites'|'recent';
export type Folder={id:string;name:string;parentId?:string};
export type NoteVersion={title:string;body:string;html:string;at:string};
export type Note={id:string;title:string;body:string;html:string;folderId:string;tags:string[];pinned:boolean;favorite?:boolean;archived:boolean;deleted:boolean;due:string;created:string;updated:string;color:string;history?:NoteVersion[]};
export type Workspace={version:3;notes:Note[];folders:Folder[];theme:'dark'|'light'|'system';lang:Language;iconMode?:'icons'|'labels'};
export const empty:Workspace={version:3,notes:[],folders:[],theme:'system',lang:'en'};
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
const searchCache=new WeakMap<Note,string>();
export function searchText(n:Note){let value=searchCache.get(n);if(value===undefined){value=[n.title,n.body,...n.tags].join(' ').normalize('NFD').replace(/\p{M}/gu,'').toLocaleLowerCase();searchCache.set(n,value);}return value;}
export function filterNotes(notes:Note[],view:View,query='',tag='',day=localDay(),folder=''):Note[]{const q=query.trim().normalize('NFD').replace(/\p{M}/gu,'').toLocaleLowerCase();const terms=q.split(/\s+/);return notes.filter(n=>(view==='trash'?n.deleted:!n.deleted&&(view==='archive'?n.archived:!n.archived&&(view==='pinned'?n.pinned:view==='favorites'?!!n.favorite:view==='recent'?Date.now()-Date.parse(n.updated)<=7*86400000:view==='today'?!!n.due&&n.due<=day:true)))&&(!folder||n.folderId===folder)&&(!tag||n.tags.includes(tag))&&(!q||terms.every(term=>searchText(n).includes(term)))).sort((a,b)=>Number(b.pinned)-Number(a.pinned)||b.updated.localeCompare(a.updated));}
export function normalizeTags(s:string){return [...new Set(s.split(',').map(t=>t.trim()).filter(Boolean))].slice(0,30);}
export function normalizeWorkspace(x:unknown):Workspace{
 if(!x||typeof x!=='object')throw new Error('Invalid workspace');
 const w=x as Record<string,unknown>;
 if((w.version!==1&&w.version!==2&&w.version!==3)||!['dark','light','system'].includes(String(w.theme))||!languageCodes.includes(String(w.lang))||!Array.isArray(w.notes))throw new Error('Invalid workspace version or settings');
 const folders:Folder[]=w.version===1?[]:(Array.isArray(w.folders)?w.folders.map(f=>{if(!f||typeof f.id!=='string'||!f.id||typeof f.name!=='string'||!f.name.trim())throw new Error('Invalid folder');if(f.parentId!==undefined&&typeof f.parentId!=='string')throw new Error('Invalid folder parent');return {id:f.id,name:f.name,parentId:f.parentId||''};}):(()=>{throw new Error('Invalid folders');})());
 if(new Set(folders.map(f=>f.id)).size!==folders.length)throw new Error('Duplicate folder ID');
 const ids=new Set(folders.map(f=>f.id));
 for(const f of folders){if(f.parentId&&!ids.has(f.parentId))throw new Error('Unknown parent folder');if(!canMoveFolder(folders,f.id,f.parentId||''))throw new Error('Folder hierarchy contains a cycle');}
 const notes:Note[]=w.notes.map(n=>{
  if(!n||typeof n!=='object'||!['id','title','body','due','created','updated','color'].every(k=>typeof n[k]==='string')||!n.id||!['pinned','archived','deleted'].every(k=>typeof n[k]==='boolean')||!Array.isArray(n.tags)||!n.tags.every((t:unknown)=>typeof t==='string'))throw new Error('Invalid note');
  if(w.version!==1&&(typeof n.html!=='string'||typeof n.folderId!=='string'||(n.folderId&&!ids.has(n.folderId))))throw new Error('Invalid note document or folder');
  if(w.version===1&&!['text','markdown','checklist','code','link'].includes(n.kind))throw new Error('Invalid legacy note');
  const {kind,...rest}=n;const history=Array.isArray(n.history)?n.history.filter((v:any)=>v&&['title','body','html','at'].every(k=>typeof v[k]==='string')&&v.title.length+v.body.length+v.html.length<=65536&&Number.isFinite(Date.parse(v.at))).slice(0,5).map((v:any)=>({title:v.title,body:v.body,html:v.html,at:v.at})):[];return {...rest,history,html:w.version===1?legacyHtml(n.body,kind):n.html,folderId:w.version===1?'':n.folderId} as Note;
 });
 if(new Set(notes.map(n=>n.id)).size!==notes.length)throw new Error('Duplicate note ID');
 return {version:3,notes,folders,theme:w.theme as Workspace['theme'],lang:w.lang as Workspace['lang'],iconMode:w.iconMode==='labels'?'labels':'icons'};
}
export function validWorkspace(x:unknown):boolean{try{normalizeWorkspace(x);return true;}catch{return false;}}
export function canMoveFolder(folders:Folder[],id:string,parentId:string):boolean{
 if(!parentId)return true;
 const parents=new Map(folders.map(f=>[f.id,f.parentId||'']));const seen=new Set<string>([id]);
 let p=parentId;while(p){if(seen.has(p)||!parents.has(p))return false;seen.add(p);p=parents.get(p)||'';}return true;
}
export function folderTree(folders:Folder[]):{folder:Folder;depth:number;path:string}[]{
 const groups=new Map<string,Folder[]>();for(const f of folders){const p=f.parentId||'';const list=groups.get(p)||[];list.push(f);groups.set(p,list);}
 for(const list of groups.values())list.sort((a,b)=>a.name.localeCompare(b.name));
 const result:{folder:Folder;depth:number;path:string}[]=[];const seen=new Set<string>();
 const walk=(id:string,depth:number,prefix:string)=>{for(const f of groups.get(id)||[]){if(seen.has(f.id))continue;seen.add(f.id);const path=prefix?prefix+' / '+f.name:f.name;result.push({folder:f,depth,path});walk(f.id,depth+1,path);}};
 walk('',0,'');return result;
}
export function deleteFolder(w:Workspace,id:string):Workspace{
 const parentId=w.folders.find(f=>f.id===id)?.parentId||'';
 return {...w,folders:w.folders.filter(f=>f.id!==id).map(f=>f.parentId===id?{...f,parentId}:f),notes:w.notes.map(n=>n.folderId===id?{...n,folderId:parentId}:n)};
}
