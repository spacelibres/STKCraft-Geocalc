'use client';
import {Children,createContext,useContext,useEffect,useState,type ReactNode} from 'react';
import {localizeTree} from '../lib/presentation/tree.mjs';
import {languages,direction,resolvePreferences,themeRoles,translateText} from '../lib/presentation/core.mjs';
type Messages=Record<string,string>;
const loaders:Record<string,()=>Promise<{default:Messages}>>={
 'zh-CN':()=>import('../lib/presentation/zh-CN.json'),
 'zh-TW':()=>import('../lib/presentation/zh-TW.json'),
 'ja':()=>import('../lib/presentation/ja.json'),
 'ko':()=>import('../lib/presentation/ko.json'),
 'es':()=>import('../lib/presentation/es.json'),
 'fr':()=>import('../lib/presentation/fr.json'),
 'de':()=>import('../lib/presentation/de.json'),
 'it':()=>import('../lib/presentation/it.json'),
 'pt':()=>import('../lib/presentation/pt.json'),
 'ru':()=>import('../lib/presentation/ru.json'),
 'ar':()=>import('../lib/presentation/ar.json'),
 'fa':()=>import('../lib/presentation/fa.json'),
 'he':()=>import('../lib/presentation/he.json'),
 'hi':()=>import('../lib/presentation/hi.json'),
 'id':()=>import('../lib/presentation/id.json'),
 'nl':()=>import('../lib/presentation/nl.json'),
 'pl':()=>import('../lib/presentation/pl.json'),
 'th':()=>import('../lib/presentation/th.json'),
 'tr':()=>import('../lib/presentation/tr.json'),
 'uk':()=>import('../lib/presentation/uk.json'),
 'vi':()=>import('../lib/presentation/vi.json'),
};
import palettes from '../public/brand/palettes.json';

type Preferences={locale:string;mode:string;palette:number};
const Context=createContext({messages:{} as Messages,preferences:{locale:'en',mode:'dark',palette:0} as Preferences,setPreferences:(_value:Preferences)=>{}});
const storageKey='stkcraft.presentation.v1';
export function PresentationProvider({children}:{children:ReactNode}){
 const [preferences,setPreferences]=useState<Preferences>({locale:'en',mode:'dark',palette:0});
 const [catalog,setCatalog]=useState({locale:"en",messages:{} as Messages});
 const [ready,setReady]=useState(false);
 useEffect(()=>{
  let saved={};try{saved=JSON.parse(localStorage.getItem(storageKey)||'{}');}catch{}
  const query=Object.fromEntries(new URLSearchParams(location.search));
  setPreferences(resolvePreferences(query,saved,navigator.language));setReady(true);
 },[]);
 useEffect(()=>{
  const locale=preferences.locale;
  if(locale==='en'||catalog.locale===locale)return;
  let active=true;
  loaders[locale]().then(({default:messages})=>{
   if(active)setCatalog({locale,messages});
  }).catch(()=>{if(active)setPreferences(p=>({...p,locale:'en'}));});
  return ()=>{active=false;};
 },[preferences.locale,catalog.locale]);
 useEffect(()=>{
  if(!ready)return;
  document.documentElement.dir=direction(preferences.locale);
  const roles=themeRoles(palettes[preferences.palette].colors,preferences.mode);
  for(const [role,color] of Object.entries(roles))document.documentElement.style.setProperty('--vi-'+role,String(color));
  document.documentElement.lang=preferences.locale;document.documentElement.dataset.theme=preferences.mode;
  try{localStorage.setItem(storageKey,JSON.stringify(preferences));}catch{}
  document.cookie=`stkcraft_locale=${preferences.locale};path=/;SameSite=Lax;max-age=31536000`;
 },[preferences,ready]);
 return <Context.Provider value={{preferences,setPreferences,messages:catalog.locale===preferences.locale?catalog.messages:{}}}>{children}</Context.Provider>;
}
export function usePresentation(){return useContext(Context);}
export function Localized({children}:{children:ReactNode}){
 const {preferences,messages}=usePresentation();return <>{Children.map(children,child=>localizeTree(child,preferences.locale,messages))}</>;
}
export function PresentationControls(){
 const {preferences,setPreferences,messages}=usePresentation();
 const t=(source:string)=>translateText(source,preferences.locale,messages);
 return <div className="presentation-controls" aria-label={t('Display preferences')}>
  <label><span>{t('Language')}</span><select aria-label={t('Language')} value={preferences.locale} onChange={e=>setPreferences({...preferences,locale:e.target.value})}>{Object.entries(languages).map(([code,name])=><option key={code} value={code} lang={code} dir={direction(code)}>{name}</option>)}</select></label>
  <label><span>{t('Appearance')}</span><select aria-label={t('Appearance')} value={preferences.mode} onChange={e=>setPreferences({...preferences,mode:e.target.value})}><option value="dark">{t('Dark')}</option><option value="light">{t('Light')}</option></select></label>
  <label><span>{t('Palette')}</span><select aria-label={t('Palette')} value={preferences.palette} onChange={e=>setPreferences({...preferences,palette:Number(e.target.value)})}>{palettes.map((p,i)=><option key={p.name} value={i}>{t(p.name)}</option>)}</select></label>
 </div>;
}
