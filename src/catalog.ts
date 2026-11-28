export type Video={id:string;title:string;url:string;type:'mp4'|'hls'|'webm';description?:string;attribution?:string};
export type Plugin={id:string;name:string;version:number;videos:Video[]};
export function parsePlugin(raw:unknown):Plugin {
 if(!raw || typeof raw!=='object') throw Error('插件格式錯誤');
 const p=raw as Plugin;
 if(p.version!==1 || typeof p.id!=='string' || !p.id.trim() || typeof p.name!=='string' || !Array.isArray(p.videos) || p.videos.length>2000) throw Error('不支援的插件格式');
 const ids=new Set<string>();
 return {id:p.id,name:p.name,version:1,videos:p.videos.map(v=>{
 if(!v || typeof v.id!=='string' || !v.id.trim() || ids.has(v.id) || typeof v.title!=='string' || typeof v.url!=='string' || !['mp4','hls','webm'].includes(v.type)) throw Error('影片資料錯誤或 ID 重複');
 const url=new URL(v.url); if(url.protocol!=='https:' || url.username || url.password) throw Error('僅接受 HTTPS 影片網址'); ids.add(v.id);
 return {id:v.id,title:v.title,url:url.href,type:v.type,description:typeof v.description==='string'?v.description:undefined,attribution:typeof v.attribution==='string'&&v.attribution.startsWith('https://commons.wikimedia.org/wiki/')?v.attribution:undefined};
 })};
}
export function read<T>(key:string,fallback:T):T {try{return JSON.parse(localStorage.getItem(key)||'null')??fallback}catch{return fallback}}
