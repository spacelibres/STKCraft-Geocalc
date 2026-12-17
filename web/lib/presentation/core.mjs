/** Presentation-only preferences. Scientific values never pass through Intl. */
export const languages=Object.freeze({
  "zh-CN": "简体中文",
  "zh-TW": "繁體中文",
  "en": "English",
  "ja": "日本語",
  "ko": "한국어",
  "es": "Español",
  "fr": "Français",
  "de": "Deutsch",
  "it": "Italiano",
  "pt": "Português",
  "ru": "Русский",
  "ar": "العربية",
  "fa": "فارسی",
  "he": "עברית",
  "hi": "हिन्दी",
  "id": "Bahasa Indonesia",
  "nl": "Nederlands",
  "pl": "Polski",
  "th": "ไทย",
  "tr": "Türkçe",
  "uk": "Українська",
  "vi": "Tiếng Việt"
});
export function normalizeLocale(value) {
 const [base,...parts]=String(value??'').toLowerCase().replaceAll('_','-').split('-');
 if(base==='zh'){
  if(parts.includes('hans'))return 'zh-CN';
  return parts.some(part=>['tw','hk','mo','hant'].includes(part))?'zh-TW':'zh-CN';
 }
 return Object.hasOwn(languages,base)?base:'en';
}
export const direction=locale=>['ar','fa','he'].includes(locale)?'rtl':'ltr';
export function resolvePreferences(query={},saved={},browser='en') {
 query=query&&typeof query==='object'?query:{};
 saved=saved&&typeof saved==='object'?saved:{};
 const locale=normalizeLocale(query.lang ?? saved.locale ?? browser);
 const mode=['light','dark'].includes(query.mode)?query.mode:['light','dark'].includes(saved.mode)?saved.mode:'dark';
 const candidate=Number(query.palette ?? saved.palette ?? 0);
 return {locale,mode,palette:Number.isInteger(candidate)&&candidate>=0&&candidate<6?candidate:0};
}
export function translateText(source,locale,messages={}) {
 if(locale==='en'||typeof source!=='string')return source;
 const text=source.trim();
 if(Object.hasOwn(messages,text))return source.replace(text,()=>messages[text]);
 for(const [template,replacement] of Object.entries(messages)) {
  if(!template.includes('{'))continue;
  const names=[];
  const pattern=template.split(/(\{[A-Za-z]+\})/).map(part=>{
   if(/^\{[A-Za-z]+\}$/.test(part)){names.push(part.slice(1,-1));return '(.+?)';}
   return part.replace(/[.*+?^${}()|[\]\\]/g,'\\$&');
  }).join('');
  const match=new RegExp('^'+pattern+'$').exec(text);
  if(match)return source.replace(text,()=>replacement.replace(/\{([A-Za-z]+)\}/g,(token,key)=>names.includes(key)?match[names.indexOf(key)+1]:token));
 }
 return source;
}
const mix=(a,b,weight)=>'#'+a.slice(1).match(/../g).map((v,i)=>Math.round(parseInt(v,16)*weight+parseInt(b.slice(1).match(/../g)[i],16)*(1-weight)).toString(16).padStart(2,'0')).join('');
const luminance=hex=>{const c=hex.slice(1).match(/../g).map(s=>parseInt(s,16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);return .2126*c[0]+.7152*c[1]+.0722*c[2];};
const readable=(color,bg)=>{for(let i=0;i<=100;i++){const c=mix(color,luminance(bg)<.2?'#ffffff':'#000000',1-i/100);const a=luminance(c),b=luminance(bg);if((Math.max(a,b)+.05)/(Math.min(a,b)+.05)>=4.5)return c;}return luminance(bg)<.2?'#ffffff':'#000000';};
const readableBoth=(color,bg,panel)=>{let result=readable(color,panel);return readable(result,bg);};
export function themeRoles(colors,mode='dark') {
 const dark=mode==='dark',background=dark?colors.deep:colors.surface,text=dark?colors.surface:colors.ink;
 const panel=dark?mix(colors.deep,colors.ink,.65):colors.card;
 return {...colors,background,text,panel,
  uiMuted:readableBoth(mix(text,background,.65),background,panel),uiPrimary:readableBoth(dark?colors.primaryOnDark:colors.primaryOnLight,background,panel),
  uiLine:mix(text,background,.2),uiSecondary:readableBoth(dark?colors.planetOnDark:colors.planetOnLight,background,panel),
  uiSuccess:readableBoth(colors.success,background,panel),uiWarning:readableBoth(colors.warning,background,panel),uiDanger:readableBoth(colors.danger,background,panel)};
}
