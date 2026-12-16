import type {Workspace} from './model';
export function moveNotes(w:Workspace,ids:string[],dest:string):Workspace{
 if(dest&&!w.folders.some(f=>f.id===dest))throw new Error('Unknown destination');
 const selected=new Set(ids);return {...w,notes:w.notes.map(n=>selected.has(n.id)&&!n.deleted?{...n,folderId:dest,updated:new Date().toISOString()}:n)};
}
export function mergeWorkspace(w:Workspace,incoming:Workspace,dest:string):Workspace{
 if(dest&&!w.folders.some(f=>f.id===dest))throw new Error('Unknown destination');
 const ids=new Map(incoming.folders.map(f=>[f.id,crypto.randomUUID()]));
 const folders=incoming.folders.map(f=>({...f,id:ids.get(f.id)!,parentId:ids.get(f.parentId||'')||dest}));
 const notes=incoming.notes.map(n=>({...n,id:crypto.randomUUID(),folderId:ids.get(n.folderId)||dest}));
 return {...w,folders:[...w.folders,...folders],notes:[...w.notes,...notes]};
}
export function subsetWorkspace(w:Workspace,scope:'all'|'folder'|'selected',folder:string,selected:string[]):Workspace{
 if(scope==='all')return w;
 const ids=new Set<string>();if(scope==='folder'){ids.add(folder);let changed=true;while(changed){changed=false;for(const f of w.folders)if(ids.has(f.parentId||'')&&!ids.has(f.id)){ids.add(f.id);changed=true;}}}
 const notes=w.notes.filter(n=>scope==='selected'?selected.includes(n.id):ids.has(n.folderId));
 for(const n of notes){let id=n.folderId;while(id){ids.add(id);id=w.folders.find(f=>f.id===id)?.parentId||'';}}
 if(scope==='folder'){let id=folder;while(id){ids.add(id);id=w.folders.find(f=>f.id===id)?.parentId||'';}}
 return {...w,notes,folders:w.folders.filter(f=>ids.has(f.id))};
}
