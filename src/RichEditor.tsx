import {useRef,useState} from 'react';
import {EditorContent,useEditor,type Editor} from '@tiptap/react';
import StarterKit from '@tiptap/starter-kit';
import Image from '@tiptap/extension-image';
import TaskList from '@tiptap/extension-task-list';
import {draggableTask} from './TaskDrag';
import {translate,type Language} from './i18n';
import Underline from '@tiptap/extension-underline';
import Link from '@tiptap/extension-link';
import Placeholder from '@tiptap/extension-placeholder';
import DOMPurify from 'dompurify';
import {Bold,Italic,Underline as UnderlineIcon,Strikethrough,Heading1,Heading2,List,ListOrdered,ListChecks,Code2,Code,Quote,ImagePlus,Link2,Undo2,Redo2,Minus} from 'lucide-react';
const imagePattern=/^data:image\/(?:png|jpeg|webp|gif);base64,[A-Za-z0-9+/=]+$/i;
export function safeHtml(html:string){
 const clean=DOMPurify.sanitize(html,{ALLOWED_TAGS:['p','div','span','br','strong','b','em','i','u','s','strike','del','h1','h2','h3','ul','ol','li','pre','code','blockquote','hr','a','img','input'],ALLOWED_ATTR:['href','src','alt','title','start','data-type','data-checked','type','checked'],ALLOW_DATA_ATTR:false,ADD_ATTR:['data-type','data-checked']});
 const doc=new DOMParser().parseFromString(clean,'text/html');
 for(const img of doc.querySelectorAll('img'))if(!imagePattern.test(img.getAttribute('src')||''))img.remove();
 for(const a of doc.querySelectorAll('a'))if(!/^(https?:\/\/|mailto:)/i.test(a.getAttribute('href')||''))a.removeAttribute('href');
 for(const input of doc.querySelectorAll('input')){if(input.type==='checkbox'&&input.parentElement?.tagName==='LI'){const li=input.parentElement;li.setAttribute('data-type','taskItem');li.setAttribute('data-checked',String(input.hasAttribute('checked')));li.parentElement?.setAttribute('data-type','taskList');}input.remove();}
 return doc.body.innerHTML;
}
const LocalImage=Image.extend({parseHTML(){return [{tag:'img[src]',getAttrs:node=>typeof node!=='string'&&imagePattern.test(node.getAttribute('src')||'')?null:false}];}}).configure({allowBase64:true});
export async function imageData(file:File):Promise<string>{
 if(!/^image\/(png|jpeg|webp|gif)$/.test(file.type)||file.size>15*1024*1024)throw new Error('Choose a PNG, JPEG, WebP or GIF under 15 MB.');
 const url=URL.createObjectURL(file);try{
 const img=new window.Image();img.src=url;await img.decode();
 if(!img.naturalWidth||!img.naturalHeight||img.naturalWidth*img.naturalHeight>50_000_000)throw new Error('Image dimensions exceed the supported limit');const ratio=Math.min(1,1800/Math.max(img.naturalWidth,img.naturalHeight));const canvas=document.createElement('canvas');canvas.width=Math.max(1,Math.round(img.naturalWidth*ratio));canvas.height=Math.max(1,Math.round(img.naturalHeight*ratio));const ctx=canvas.getContext('2d');if(!ctx)throw new Error('Image decoder unavailable');ctx.drawImage(img,0,0,canvas.width,canvas.height);
 let data=canvas.toDataURL('image/webp',.85);if(data.length>2_000_000)data=canvas.toDataURL('image/webp',.6);if(data.length>2_000_000){ctx.globalCompositeOperation='destination-over';ctx.fillStyle='#fff';ctx.fillRect(0,0,canvas.width,canvas.height);data=canvas.toDataURL('image/jpeg',.65);}
 if(!imagePattern.test(data)||data.length>2_000_000)throw new Error('Image is too large after compression');return data;
 }finally{URL.revokeObjectURL(url);}
}
type Props={html:string;lang:Language;iconMode?:'icons'|'labels';readOnly:boolean;onChange:(html:string,plain:string)=>void;onError:(s:string)=>void};
export default function RichEditor({html,lang,iconMode='icons',readOnly,onChange,onError}:Props){
 const input=useRef<HTMLInputElement>(null),editorRef=useRef<Editor|null>(null),latest=useRef({onChange,onError,readOnly});latest.current={onChange,onError,readOnly};
 const [linkOpen,setLinkOpen]=useState(false),[linkUrl,setLinkUrl]=useState('');
 const tr=(a:string,b:string)=>translate(lang,a,b);
 async function insert(files:File[],ed:Editor|null){if(!ed||ed.isDestroyed||latest.current.readOnly)return;for(const file of files){try{const src=await imageData(file);if(ed.isDestroyed||latest.current.readOnly)return;ed.chain().focus().setImage({src,alt:file.name.slice(0,120)}).run();}catch(e){latest.current.onError(String(e));}}}
 const editor=useEditor({extensions:[StarterKit.configure({heading:{levels:[1,2,3]}}),Underline,TaskList,draggableTask(lang),LocalImage,Link.configure({openOnClick:false,autolink:false,protocols:['http','https','mailto']}),Placeholder.configure({placeholder:tr('Start writing…','Empieza a escribir…')})],content:safeHtml(html),editable:!readOnly,editorProps:{attributes:{class:'richDocument','aria-label':tr('Note description','Descripción de la nota')},transformPastedHTML:safeHtml,handlePaste:(_view,event)=>{const files=Array.from(event.clipboardData?.files||[]).filter(f=>f.type.startsWith('image/'));if(!files.length)return false;event.preventDefault();void insert(files,editorRef.current);return true;},handleDrop:(_view,event,_slice,moved)=>{if(moved)return false;const files=Array.from(event.dataTransfer?.files||[]).filter(f=>f.type.startsWith('image/'));if(!files.length)return false;event.preventDefault();void insert(files,editorRef.current);return true;}},onUpdate:({editor})=>latest.current.onChange(editor.getHTML(),editor.getText({blockSeparator:'\n'}))},[readOnly,lang]);
 editorRef.current=editor;
 if(!editor)return null;
 const tool=(label:string,I:typeof Bold,run:()=>void,active=false,disabled=false)=><button type="button" className={'icon '+(active?'active':'')} aria-label={label} title={label} data-tip={label} disabled={disabled} onMouseDown={e=>e.preventDefault()} onClick={run}><I size={16}/>{iconMode==='labels'&&<span>{label}</span>}</button>;
 const link=()=>{setLinkUrl(editor.getAttributes('link').href||'');setLinkOpen(true);};
 const applyLink=()=>{const url=linkUrl.trim();if(url&&!/^(https?:\/\/|mailto:)/i.test(url)){latest.current.onError(tr('Use an HTTP, HTTPS or mailto address.','Usa una dirección HTTP, HTTPS o mailto.'));return;}const command=editor.chain().focus().extendMarkRange('link');if(url)command.setLink({href:url}).run();else command.unsetLink().run();setLinkOpen(false);};
 return <div className="richEditor">{!readOnly&&<div className="richToolbar" role="toolbar" aria-label={tr('Formatting','Formato')}>
 {tool(tr('Bold','Negrita'),Bold,()=>editor.chain().focus().toggleBold().run(),editor.isActive('bold'))}
 {tool(tr('Italic','Cursiva'),Italic,()=>editor.chain().focus().toggleItalic().run(),editor.isActive('italic'))}
 {tool(tr('Underline','Subrayado'),UnderlineIcon,()=>editor.chain().focus().toggleUnderline().run(),editor.isActive('underline'))}
 {tool(tr('Strikethrough','Tachado'),Strikethrough,()=>editor.chain().focus().toggleStrike().run(),editor.isActive('strike'))}<i/>
 {tool(tr('Heading 1','Título 1'),Heading1,()=>editor.chain().focus().toggleHeading({level:1}).run(),editor.isActive('heading',{level:1}))}
 {tool(tr('Heading 2','Título 2'),Heading2,()=>editor.chain().focus().toggleHeading({level:2}).run(),editor.isActive('heading',{level:2}))}
 {tool(tr('Bullet list','Lista de viñetas'),List,()=>editor.chain().focus().toggleBulletList().run(),editor.isActive('bulletList'))}
 {tool(tr('Numbered list','Lista numerada'),ListOrdered,()=>editor.chain().focus().toggleOrderedList().run(),editor.isActive('orderedList'))}
 {tool(tr('Task list','Lista de tareas'),ListChecks,()=>editor.chain().focus().toggleTaskList().run(),editor.isActive('taskList'))}<i/>
 {tool(tr('Code block','Bloque de código'),Code2,()=>editor.chain().focus().toggleCodeBlock().run(),editor.isActive('codeBlock'))}
 {tool(tr('Inline code','Código en línea'),Code,()=>editor.chain().focus().toggleCode().run(),editor.isActive('code'))}
 {tool(tr('Quote','Cita'),Quote,()=>editor.chain().focus().toggleBlockquote().run(),editor.isActive('blockquote'))}
 {tool(tr('Divider','Separador'),Minus,()=>editor.chain().focus().setHorizontalRule().run())}
 {tool(tr('Link','Enlace'),Link2,link,editor.isActive('link'))}
 {tool(tr('Insert image (or paste)','Insertar imagen (o pegar)'),ImagePlus,()=>input.current?.click())}<i/>
 {tool(tr('Undo','Deshacer'),Undo2,()=>editor.chain().focus().undo().run(),false,!editor.can().undo())}
 {tool(tr('Redo','Rehacer'),Redo2,()=>editor.chain().focus().redo().run(),false,!editor.can().redo())}
 <input ref={input} type="file" accept="image/png,image/jpeg,image/webp,image/gif" multiple hidden onChange={e=>{const files=Array.from(e.target.files||[]);e.target.value='';void insert(files,editor);}}/>
 </div>}{linkOpen&&!readOnly&&<form className="richLink" onSubmit={event=>{event.preventDefault();applyLink();}}><input autoFocus aria-label={tr('Link URL','Dirección del enlace')} placeholder="https://…" value={linkUrl} onChange={event=>setLinkUrl(event.target.value)} onKeyDown={event=>{if(event.key==='Escape'){event.stopPropagation();setLinkOpen(false);editor.commands.focus();}}}/><button type="submit" className="primary">{tr('Apply','Aplicar')}</button><button type="button" className="secondary" onClick={()=>{setLinkOpen(false);editor.commands.focus();}}>{tr('Cancel','Cancelar')}</button></form>}<EditorContent editor={editor} className="richContent"/></div>;
}
