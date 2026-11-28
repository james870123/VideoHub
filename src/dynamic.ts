import { invoke } from '@tauri-apps/api/core';
import { parsePlugin, type Plugin } from './catalog';
export const DYNAMIC_ID = 'commons-bbb';
type Payload = {status:number;content_type:string;body:string};
// Declarative JSON field mapping for the supported Commons API.
const rules = { rows: 'query.pages', id: 'pageid', title: 'title', url: 'imageinfo.0.url', mime: 'imageinfo.0.mime' } as const;
function field(value:unknown,path:string):unknown {
  for (const part of path.split('.')) {
    if (!value || typeof value !== 'object' || !Object.prototype.hasOwnProperty.call(value,part)) return undefined;
    value=(value as Record<string,unknown>)[part];
  }
  return value;
}
export function parseCommons(raw:unknown):Plugin {
  const rows=field(raw,rules.rows);
  if(!Array.isArray(rows)) throw Error('JSON 結構錯誤');
  const videos=rows.flatMap(row=>{
    const id=field(row,rules.id), title=field(row,rules.title), url=field(row,rules.url), mime=field(row,rules.mime);
    if(typeof id!=='number'||typeof title!=='string'||typeof url!=='string'||mime!=='video/webm') return [];
    const u=new URL(url);
    if(u.protocol!=='https:'||u.hostname!=='upload.wikimedia.org'||u.username||u.password||u.port) return [];
    return [{id:String(id),title:title.replace(/^File:/,'').replace(/\.webm$/i,''),url:u.href,type:'webm',description:'© Blender Foundation · CC BY 3.0 · Wikimedia Commons', attribution:'https://commons.wikimedia.org/wiki/'+encodeURIComponent(title.replace(/ /g,'_'))}];
  });
  if(!videos.length) throw Error('沒有相容的公開影片');
  return parsePlugin({id:DYNAMIC_ID,name:'Blender 開放影片',version:1,videos});
}
export async function loadCommons(){
  const response=await invoke<Payload>('fetch_catalog',{provider:DYNAMIC_ID});
  return {plugin:parseCommons(JSON.parse(response.body)),status:response.status};
}
export async function checkHtml(){
  const response=await invoke<Payload>('fetch_catalog',{provider:'html-check'});
  // Detached document; never insert remote HTML into the UI.
  const doc=new DOMParser().parseFromString(response.body,'text/html');
  return {status:response.status,title:doc.querySelector('h1')?.textContent?.trim()??'',selector:'h1'};
}
