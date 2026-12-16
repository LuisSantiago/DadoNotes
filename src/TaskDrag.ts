import TaskItem from '@tiptap/extension-task-item';
import type {Editor} from '@tiptap/core';
import {compactDragImage} from './drag';
import {translate,type Language} from './i18n';
const sources=new WeakMap<Editor,()=>number|undefined>();
export function draggableTask(lang:Language){
 return TaskItem.extend({
 addNodeView(){
 const parent=this.parent?.();
 return props=>{
  if(!parent)throw new Error('Task view unavailable');
  const view=parent(props);const dom=view.dom as HTMLElement;const editor=props.editor;
  const handle=document.createElement('button');handle.type='button';handle.className='taskGrip';handle.textContent='⠿';handle.title=translate(lang,'Drag task','Arrastrar tarea');handle.setAttribute('aria-label',handle.title);handle.contentEditable='false';handle.draggable=true;dom.prepend(handle);
  const ownPos=()=>typeof props.getPos==='function'?props.getPos():undefined;
  const clear=()=>{sources.delete(editor);editor.view.dom.querySelectorAll('.taskDropBefore,.taskDropAfter,.taskDragging').forEach(el=>el.classList.remove('taskDropBefore','taskDropAfter','taskDragging'));};
  function move(source:number,target:number,after:boolean){
   const state=editor.state;if(source===target)return false;
   const a=state.doc.resolve(source),b=state.doc.resolve(target),node=state.doc.nodeAt(source),other=state.doc.nodeAt(target);
   if(!node||!other||node.type.name!=='taskItem'||other.type.name!=='taskItem'||a.parent.type.name!=='taskList'||b.parent.type.name!=='taskList'||a.start()!==b.start())return false;
   const end=target+(after?other.nodeSize:0);if(end===source||end===source+node.nodeSize)return false;
   const tr=state.tr.delete(source,source+node.nodeSize);const pos=tr.mapping.map(end);tr.insert(pos,node);editor.view.dispatch(tr.scrollIntoView());return true;
  }
  handle.addEventListener('dragstart',e=>{if(!editor.isEditable||!e.dataTransfer){e.preventDefault();return;}e.stopPropagation();sources.set(editor,ownPos);e.dataTransfer.setData('application/x-dadonotes-task','move');e.dataTransfer.effectAllowed='move';compactDragImage(e,1,true);dom.classList.add('taskDragging');});
  handle.addEventListener('dragend',clear);
  dom.addEventListener('dragover',e=>{if(!sources.has(editor)||!editor.isEditable)return;e.preventDefault();e.stopPropagation();if(e.dataTransfer)e.dataTransfer.dropEffect='move';const box=dom.getBoundingClientRect();const after=e.clientY>box.top+box.height/2;dom.classList.toggle('taskDropBefore',!after);dom.classList.toggle('taskDropAfter',after);});
  dom.addEventListener('dragleave',e=>{if(!dom.contains(e.relatedTarget as Node|null))dom.classList.remove('taskDropBefore','taskDropAfter');});
  dom.addEventListener('drop',e=>{const src=sources.get(editor);if(!src)return;e.preventDefault();e.stopPropagation();const a=src(),b=ownPos();const box=dom.getBoundingClientRect();if(a!==undefined&&b!==undefined)move(a,b,e.clientY>box.top+box.height/2);clear();});
  handle.addEventListener('keydown',e=>{if(!editor.isEditable||!['ArrowUp','ArrowDown'].includes(e.key))return;e.preventDefault();e.stopPropagation();const pos=ownPos();if(pos===undefined)return;const resolved=editor.state.doc.resolve(pos),index=resolved.index(),list=resolved.parent;const down=e.key==='ArrowDown';if(down&&index+1<list.childCount)move(pos,pos+list.child(index).nodeSize,true);else if(!down&&index>0)move(pos,pos-list.child(index-1).nodeSize,false);});
  return {...view,stopEvent:event=>handle.contains(event.target as Node)||!!view.stopEvent?.(event),destroy:()=>{view.destroy?.();}};
 };
 }
 }).configure({nested:true});
}
