import {escapeHtml,type Note,type NoteVersion} from './model.ts';
export const productivity={
 en:['Sort notes','Recently changed','Title','Created','Due date','Templates','Meeting','Daily planning','Checklist','Import text / Markdown','Export text / Markdown','History','Save a version','Restore version?','Words','Tasks','No saved versions','Clear history','Search in current view'],
 es:['Ordenar notas','Última modificación','Título','Creación','Fecha límite','Plantillas','Reunión','Plan diario','Lista de tareas','Importar texto / Markdown','Exportar texto / Markdown','Historial','Guardar versión','¿Restaurar esta versión?','Palabras','Tareas','No hay versiones guardadas','Borrar historial','Buscar en la vista actual'],
 pt:['Ordenar notas','Alteração recente','Título','Criação','Data limite','Modelos','Reunião','Plano diário','Lista de tarefas','Importar texto / Markdown','Exportar texto / Markdown','Histórico','Guardar versão','Restaurar versão?','Palavras','Tarefas','Sem versões guardadas','Limpar histórico','Pesquisar na vista atual'],
 fr:['Trier les notes','Dernière modification','Titre','Création','Échéance','Modèles','Réunion','Plan quotidien','Liste de tâches','Importer texte / Markdown','Exporter texte / Markdown','Historique','Enregistrer une version','Restaurer la version ?','Mots','Tâches','Aucune version','Effacer l’historique','Chercher dans la vue actuelle'],
 de:['Notizen sortieren','Zuletzt geändert','Titel','Erstellt','Fälligkeitsdatum','Vorlagen','Besprechung','Tagesplanung','Aufgabenliste','Text / Markdown importieren','Text / Markdown exportieren','Verlauf','Version speichern','Version wiederherstellen?','Wörter','Aufgaben','Keine Versionen gespeichert','Verlauf löschen','In aktueller Ansicht suchen'],
 zh:['排序笔记','最近修改','标题','创建时间','截止日期','模板','会议','每日计划','任务列表','导入文本 / Markdown','导出文本 / Markdown','历史记录','保存版本','恢复版本？','字词','任务','没有已保存的版本','清除历史','在当前视图中搜索'],
 hi:['नोट क्रमबद्ध करें','हाल का बदलाव','शीर्षक','बनाया गया','नियत तारीख','टेम्पलेट','बैठक','दैनिक योजना','कार्य सूची','टेक्स्ट / Markdown आयात','टेक्स्ट / Markdown निर्यात','इतिहास','संस्करण सहेजें','संस्करण पुनर्स्थापित करें?','शब्द','कार्य','कोई संस्करण सहेजा नहीं','इतिहास साफ़ करें','वर्तमान दृश्य में खोजें'],
 ar:['ترتيب الملاحظات','آخر تعديل','العنوان','الإنشاء','تاريخ الاستحقاق','القوالب','اجتماع','التخطيط اليومي','قائمة المهام','استيراد نص / Markdown','تصدير نص / Markdown','السجل','حفظ إصدار','استعادة الإصدار؟','الكلمات','المهام','لا توجد إصدارات محفوظة','مسح السجل','البحث في العرض الحالي'],
 ru:['Сортировать заметки','Недавно изменённые','Заголовок','Создано','Срок','Шаблоны','Встреча','План на день','Список задач','Импорт текста / Markdown','Экспорт текста / Markdown','История','Сохранить версию','Восстановить версию?','Слова','Задачи','Нет сохранённых версий','Очистить историю','Искать в текущем представлении'],
 ja:['ノートの並べ替え','最終更新','タイトル','作成日','期限','テンプレート','会議','日次計画','タスクリスト','テキスト / Markdown を読み込む','テキスト / Markdown を書き出す','履歴','バージョンを保存','バージョンを復元しますか？','単語','タスク','保存済みバージョンなし','履歴を消去','現在のビューで検索'],
 id:['Urutkan catatan','Terakhir diubah','Judul','Dibuat','Tenggat','Templat','Rapat','Rencana harian','Daftar tugas','Impor teks / Markdown','Ekspor teks / Markdown','Riwayat','Simpan versi','Pulihkan versi?','Kata','Tugas','Tidak ada versi tersimpan','Hapus riwayat','Cari di tampilan saat ini'],
 bn:['নোট সাজান','সাম্প্রতিক পরিবর্তন','শিরোনাম','তৈরি','শেষ তারিখ','টেমপ্লেট','সভা','দৈনিক পরিকল্পনা','কাজের তালিকা','টেক্সট / Markdown আমদানি','টেক্সট / Markdown রপ্তানি','ইতিহাস','সংস্করণ সংরক্ষণ','সংস্করণ পুনরুদ্ধার?','শব্দ','কাজ','কোনো সংস্করণ নেই','ইতিহাস মুছুন','বর্তমান ভিউতে অনুসন্ধান']
};
export type NoteSort='updated'|'title'|'created'|'due';
export function sortNotes(notes:Note[],sort:NoteSort,lang:string){return [...notes].sort((a,b)=>Number(b.pinned)-Number(a.pinned)||(sort==='title'?a.title.localeCompare(b.title,lang):sort==='created'?b.created.localeCompare(a.created):sort==='due'?(a.due||'9999').localeCompare(b.due||'9999'):b.updated.localeCompare(a.updated)));}
export function noteStats(n:Note){const text=n.body.trim();const matches=n.html.match(/data-checked="(?:true|false)"/g)||[];return {words:text?text.split(/\s+/u).length:0,done:matches.filter(s=>s.includes('true')).length,tasks:matches.length};}
export function checkpoint(n:Note,force=false,now=new Date()):NoteVersion[]{
 const previous=n.history||[];
 // Keep versions small and avoid duplicating large image attachments.
 if(n.html.length+n.body.length+n.title.length>64*1024||(!n.title.trim()&&!n.body.trim()))return previous;
 if(previous[0]?.title===n.title&&previous[0]?.html===n.html)return previous;
 if(!force&&previous[0]&&now.getTime()-Date.parse(previous[0].at)<5*60_000)return previous;
 return [{title:n.title,body:n.body,html:n.html,at:now.toISOString()},...previous].slice(0,5);
}
export function template(type:number,lang:keyof typeof productivity){
 const t=productivity[lang];const labels={
 en:['Participants','Agenda','Decisions','Next steps','Priorities','Notes','Task'],
 es:['Participantes','Agenda','Decisiones','Próximos pasos','Prioridades','Notas','Tarea'],
 pt:['Participantes','Agenda','Decisões','Próximos passos','Prioridades','Notas','Tarefa'],
 fr:['Participants','Ordre du jour','Décisions','Prochaines étapes','Priorités','Notes','Tâche'],
 de:['Teilnehmende','Tagesordnung','Entscheidungen','Nächste Schritte','Prioritäten','Notizen','Aufgabe'],
 zh:['参与者','议程','决定','后续步骤','优先事项','笔记','任务'],
 hi:['प्रतिभागी','कार्यसूची','निर्णय','अगले कदम','प्राथमिकताएँ','नोट्स','कार्य'],
 ar:['المشاركون','جدول الأعمال','القرارات','الخطوات التالية','الأولويات','ملاحظات','مهمة'],
 ru:['Участники','Повестка','Решения','Следующие шаги','Приоритеты','Заметки','Задача'],
 ja:['参加者','議題','決定事項','次のステップ','優先事項','メモ','タスク'],
 id:['Peserta','Agenda','Keputusan','Langkah berikutnya','Prioritas','Catatan','Tugas'],
 bn:['অংশগ্রহণকারী','আলোচ্যসূচি','সিদ্ধান্ত','পরবর্তী পদক্ষেপ','অগ্রাধিকার','নোট','কাজ']
 }[lang];
 const title=t[6+type];
 const heading=(s:string)=>'<h2>'+escapeHtml(s)+'</h2><p></p>';
 const tasks='<ul data-type="taskList"><li data-type="taskItem" data-checked="false"><p>'+escapeHtml(labels[6])+'</p></li></ul><p></p>';
 const html=type===0?labels.slice(0,4).map(heading).join('')+tasks:type===1?heading(labels[4])+tasks+heading(labels[5]):tasks;
 return {title,body:type===0?labels.slice(0,4).join('\n'):type===1?labels.slice(4,6).join('\n'):labels[6],html};
}
export function noteMarkdown(n:Note):string{
 const root=new DOMParser().parseFromString(n.html,'text/html').body;
 function render(node:Node):string{
  if(node.nodeType===Node.TEXT_NODE)return node.textContent||'';
  if(!(node instanceof Element))return '';
  const tag=node.tagName.toLowerCase(),inside=()=>Array.from(node.childNodes).map(render).join('');
  if(/^h[1-6]$/.test(tag))return '\n'+'#'.repeat(Number(tag[1]))+' '+inside().trim()+'\n\n';
  if(tag==='p')return inside()+'\n\n';
  if(tag==='br')return '\n';
  if(tag==='strong'||tag==='b')return '**'+inside()+'**';
  if(tag==='em'||tag==='i')return '*'+inside()+'*';
  if(tag==='s'||tag==='strike')return '~~'+inside()+'~~';
  if(tag==='pre')return '\n```\n'+(node.textContent||'')+'\n```\n\n';
  if(tag==='code')return '`'+inside().replace(/`/g,'\\`')+'`';
  if(tag==='blockquote')return inside().trim().split('\n').map(l=>'> '+l).join('\n')+'\n\n';
  if(tag==='hr')return '\n---\n\n';
  if(tag==='li'){const checked=node.getAttribute('data-checked');return (checked!==null?'- ['+(checked==='true'?'x':' ')+'] ':node.parentElement?.tagName==='OL'?'1. ':'- ')+inside().trim()+'\n';}
  if(tag==='a'){const href=node.getAttribute('href')||'';return /^(https?:|mailto:)/i.test(href)?'['+inside()+']('+href+')':inside();}
  // Preserve embedded images in Markdown, never fetch a remote resource.
  if(tag==='img'){const src=node.getAttribute('src')||'';return /^data:image\/(png|jpeg|webp|gif);base64,/.test(src)?'![]('+src+')\n\n':'';}
  if(['script','style','iframe','object'].includes(tag))return '';
  return inside();
 }
 return '# '+n.title+'\n\n'+Array.from(root.childNodes).map(render).join('').trim()+'\n';
}
