'use client';
import {Children,createContext,useContext,useEffect,useState,type ReactNode} from 'react';
import {localizeTree} from '../lib/presentation/tree.mjs';
import {resolvePreferences,themeRoles,translateText} from '../lib/presentation/core.mjs';
import messages from '../lib/presentation/zh-CN.json';
import palettes from '../public/brand/palettes.json';

type Preferences={locale:string;mode:string;palette:number};
const Context=createContext({preferences:{locale:'en',mode:'dark',palette:0} as Preferences,setPreferences:(_value:Preferences)=>{}});
const storageKey='stkcraft.presentation.v1';
export function PresentationProvider({children}:{children:ReactNode}){
 const [preferences,setPreferences]=useState<Preferences>({locale:'en',mode:'dark',palette:0});
 const [ready,setReady]=useState(false);
 useEffect(()=>{
  let saved={};try{saved=JSON.parse(localStorage.getItem(storageKey)||'{}');}catch{}
  const query=Object.fromEntries(new URLSearchParams(location.search));
  setPreferences(resolvePreferences(query,saved,navigator.language));setReady(true);
 },[]);
 useEffect(()=>{
  if(!ready)return;
  const roles=themeRoles(palettes[preferences.palette].colors,preferences.mode);
  for(const [role,color] of Object.entries(roles))document.documentElement.style.setProperty('--vi-'+role,String(color));
  document.documentElement.lang=preferences.locale;document.documentElement.dataset.theme=preferences.mode;
  try{localStorage.setItem(storageKey,JSON.stringify(preferences));}catch{}
  document.cookie=`stkcraft_locale=${preferences.locale};path=/;SameSite=Lax;max-age=31536000`;
 },[preferences,ready]);
 return <Context.Provider value={{preferences,setPreferences}}>{children}</Context.Provider>;
}
export function usePresentation(){return useContext(Context);}
export function Localized({children}:{children:ReactNode}){
 const {preferences}=usePresentation();return <>{Children.map(children,child=>localizeTree(child,preferences.locale,messages))}</>;
}
export function PresentationControls(){
 const {preferences,setPreferences}=usePresentation();
 const t=(source:string)=>translateText(source,preferences.locale,messages);
 return <div className="presentation-controls" aria-label={t('Display preferences')}>
  <label><span>{t('Language')}</span><select aria-label={t('Language')} value={preferences.locale} onChange={e=>setPreferences({...preferences,locale:e.target.value})}><option value="en">English</option><option value="zh-CN">{t('Simplified Chinese')}</option></select></label>
  <label><span>{t('Appearance')}</span><select aria-label={t('Appearance')} value={preferences.mode} onChange={e=>setPreferences({...preferences,mode:e.target.value})}><option value="dark">{t('Dark')}</option><option value="light">{t('Light')}</option></select></label>
  <label><span>{t('Palette')}</span><select aria-label={t('Palette')} value={preferences.palette} onChange={e=>setPreferences({...preferences,palette:Number(e.target.value)})}>{palettes.map((p,i)=><option key={p.name} value={i}>{t(p.name)}</option>)}</select></label>
 </div>;
}
