export function compactDragImage(event:DragEvent|{dataTransfer:DataTransfer;clientX:number;clientY:number},count=1,task=false){
 const el=document.createElement('div');el.className='compactDrag';el.textContent=task?'☑':count>1?'▤ '+count:'▤';document.body.appendChild(el);
 event.dataTransfer?.setDragImage(el,12,12);setTimeout(()=>el.remove(),0);
}
