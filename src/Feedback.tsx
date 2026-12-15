import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {openUrl} from '@tauri-apps/plugin-opener';
export type FeedbackKind='bugs'|'feature_requests'|'contacts';
const base='https://github.com/LuisSantiago/DadoNotes/issues/new';
export default function Feedback({lang,initial}:{lang:'en'|'es';initial:FeedbackKind}){
 const es=lang==='es', [kind,setKind]=useState(initial),[title,setTitle]=useState(''),[description,setDescription]=useState(''),[email,setEmail]=useState(''),[configured,setConfigured]=useState(false),[busy,setBusy]=useState(false),[status,setStatus]=useState('');
 useEffect(()=>{void invoke<boolean>('feedback_available').then(setConfigured).catch(()=>setConfigured(false));},[]);
 async function send(){if(busy)return;setBusy(true);setStatus('');try{await invoke('submit_feedback',{kind,title:title.trim(),description:description.trim(),email:email.trim(),language:lang});setStatus(es?'Enviado correctamente.':'Sent successfully.');setTitle('');setDescription('');setEmail('');}catch(e){setStatus(String(e));}finally{setBusy(false);}}
 return <form className="feedbackForm" onSubmit={e=>{e.preventDefault();void send();}}>
 <div className="editModes">{(['bugs','feature_requests','contacts'] as const).map(k=><button type="button" className={k===kind?'selected':''} key={k} onClick={()=>{setKind(k);setStatus('');}}>{k==='bugs'?'Bugs':k==='feature_requests'?(es?'Funcionalidades':'Features'):(es?'Contacto':'Contact')}</button>)}</div>
 <label className="field">{es?'Correo electrónico':'Email'}<input type="email" required={kind==='contacts'} maxLength={254} value={email} onChange={e=>setEmail(e.target.value)}/></label>
 <label className="field">{es?'Asunto':'Title'}<input required maxLength={180} value={title} onChange={e=>setTitle(e.target.value)}/></label>
 <label className="field">{es?'Mensaje':'Description'}<textarea rows={5} required maxLength={6000} value={description} onChange={e=>setDescription(e.target.value)}/></label>
 <p className="muted">{es?'Al enviar se adjuntan versión, sistema operativo, arquitectura e idioma. No incluyas notas privadas, contraseñas ni archivos de copia.':'Version, OS, architecture and language are included when you send. Do not include private notes, passwords or backup files.'}</p>
 {!configured&&<p className="muted">{es?'El servicio de soporte Dado necesita el ID de aplicación configurado en la compilación. Puedes usar GitHub sin enviar el contenido de este formulario automáticamente.':'Dado support requires an application ID configured at build time. You can use GitHub without automatically sending the contents of this form.'}</p>}
 {status&&<p role="status">{status}</p>}
 <div className="support"><button className="primary" type="submit" disabled={!configured||busy||!title.trim()||!description.trim()||(kind==='contacts'&&!email.trim())}>{busy?(es?'Enviando…':'Sending…'):(es?'Enviar':'Send')}</button><button type="button" className="secondary" onClick={()=>void openUrl(base+'?template='+(kind==='feature_requests'?'feature_request.md':'bug_report.md')).catch(e=>setStatus(String(e)))}>GitHub</button></div>
 </form>;
}