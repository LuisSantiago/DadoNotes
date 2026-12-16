import {useEffect,useState} from 'react';
import {invoke} from '@tauri-apps/api/core';
import {openUrl} from '@tauri-apps/plugin-opener';
import {translate,dictionary,type Language} from './i18n';
export type FeedbackKind='bugs'|'feature_requests'|'contacts';
const base='https://github.com/LuisSantiago/DadoNotes/issues/new';
export default function Feedback({lang,initial}:{lang:Language;initial:FeedbackKind}){
 const tr=(a:string,b:string)=>translate(lang,a,b),t=dictionary(lang), [kind,setKind]=useState(initial),[title,setTitle]=useState(''),[description,setDescription]=useState(''),[email,setEmail]=useState(''),[configured,setConfigured]=useState(false),[busy,setBusy]=useState(false),[status,setStatus]=useState('');
 useEffect(()=>{void invoke<boolean>('feedback_available').then(setConfigured).catch(()=>setConfigured(false));},[]);
 async function send(){if(busy)return;setBusy(true);setStatus('');try{await invoke('submit_feedback',{kind,title:title.trim(),description:description.trim(),email:email.trim(),language:lang});setStatus(tr('Sent successfully.','Enviado correctamente.'));setTitle('');setDescription('');setEmail('');}catch(e){setStatus(String(e));}finally{setBusy(false);}}
 return <form className="feedbackForm" onSubmit={e=>{e.preventDefault();void send();}}>
 <div className="editModes">{(['bugs','feature_requests','contacts'] as const).map(k=><button type="button" className={k===kind?'selected':''} key={k} onClick={()=>{setKind(k);setStatus('');}}>{k==='bugs'?'Bugs':k==='feature_requests'?(tr('Features','Funcionalidades')):(tr('Contact','Contacto'))}</button>)}</div>
 <label className="field">{tr('Email','Correo electrónico')}<input type="email" required={kind==='contacts'} maxLength={254} value={email} onChange={e=>setEmail(e.target.value)}/></label>
 <label className="field">{t.title}<input required maxLength={180} value={title} onChange={e=>setTitle(e.target.value)}/></label>
 <label className="field">{tr('Description','Mensaje')}<textarea rows={5} required maxLength={6000} value={description} onChange={e=>setDescription(e.target.value)}/></label>
 <p className="muted">{tr("Version, OS, architecture and language are included when you send. Do not include private notes, passwords or backup files.","Al enviar se adjuntan versión, sistema operativo, arquitectura e idioma. No incluyas notas privadas, contraseñas ni archivos de copia.")}</p>
 {!configured&&<p className="muted">{tr("Dado support requires an application ID configured at build time. You can use GitHub without automatically sending the contents of this form.","El servicio de soporte Dado necesita el ID de aplicación configurado en la compilación. Puedes usar GitHub sin enviar el contenido de este formulario automáticamente.")}</p>}
 {status&&<p role="status">{status}</p>}
 <div className="support"><button className="primary" type="submit" disabled={!configured||busy||!title.trim()||!description.trim()||(kind==='contacts'&&!email.trim())}>{busy?(tr('Sending…','Enviando…')):(tr('Send','Enviar'))}</button><button type="button" className="secondary" onClick={()=>void openUrl(base+'?template='+(kind==='feature_requests'?'feature_request.md':'bug_report.md')).catch(e=>setStatus(String(e)))}>GitHub</button></div>
 </form>;
}