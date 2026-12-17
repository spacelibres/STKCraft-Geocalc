import test from 'node:test';
import assert from 'node:assert/strict';
import {normalizeLocale,resolvePreferences,translateText,themeRoles} from '../lib/presentation/core.mjs';
import {readFileSync} from 'node:fs';
import {createElement as h} from 'react';
import {renderToStaticMarkup} from 'react-dom/server';
import {localizeTree} from '../lib/presentation/tree.mjs';
import {names} from '../lib/catalog.ts';

test('all calculation families and selectable example explanations are translated',()=>{
 const messages=JSON.parse(readFileSync(new URL('../lib/presentation/zh-CN.json',import.meta.url)));
 const examples=JSON.parse(readFileSync(new URL('../lib/examples.json',import.meta.url)));
 for(const pair of Object.values(names))for(const text of pair)assert.ok(messages[text],text);
 for(const example of examples)for(const key of ['title','explanation','output','requirement'])if(example[key])assert.ok(messages[example[key]],example[key]);
});

test('React presentation translation preserves raw fields, code and request values',()=>{
 const dictionary={Calculate:'计算',Target:'目标',Moon:'月球'};
 const tree=h('main',null,h('button',null,'Calculate'),h('input',{'aria-label':'Target',value:'301',readOnly:true}),h('strong',{'data-raw':true},'Moon'),h('code',null,'Calculate'),h('span',null,'57.212756593953834'));
 const markup=renderToStaticMarkup(localizeTree(tree,'zh-CN',dictionary));
 assert.match(markup,/<button>计算<\/button>/);assert.match(markup,/aria-label="目标"/);assert.match(markup,/value="301"/);
 assert.match(markup,/>Moon<\/strong>/);assert.match(markup,/<code>Calculate<\/code>/);assert.match(markup,/57\.212756593953834/);
 assert.equal(renderToStaticMarkup(localizeTree(tree,'en',dictionary)),renderToStaticMarkup(tree));
});

test('locale precedence and invalid persisted settings are deterministic',()=>{
 assert.equal(normalizeLocale('zh-Hans-CN'),'zh-CN');
 assert.equal(normalizeLocale('fr-FR'),'fr');
 assert.deepEqual(resolvePreferences({lang:'zh-CN',mode:'light'},{locale:'en',mode:'dark',palette:0},'en'),{locale:'zh-CN',mode:'light',palette:0});
 assert.deepEqual(resolvePreferences({}, {locale:'invalid',mode:'broken',palette:999},'en-US'),{locale:'en',mode:'dark',palette:0});
 assert.deepEqual(resolvePreferences(null,null,'en'),{locale:'en',mode:'dark',palette:0});
});
test('translation preserves numeric bytes, identifiers and unknown messages',()=>{
 const messages={'Calculate':'计算','Showing ET {current} s · updating to ET {next} s':'当前 ET {current} 秒 · 正在更新至 ET {next} 秒'};
 assert.equal(translateText('Calculate','zh-CN',messages),'计算');
 assert.equal(translateText('Calculate','en',messages),'Calculate');
 for(const raw of ['0.9985509767065909','57.212756593953834','state_vector','IAU_MOON','SPICE(BODIESNOTDISTINCT)','2016-12-31T23:59:60.5Z'])assert.equal(translateText(raw,'zh-CN',messages),raw);
 assert.equal(translateText('Showing ET -0.000000001 s · updating to ET 536500868.6839298 s','zh-CN',messages),'当前 ET -0.000000001 秒 · 正在更新至 ET 536500868.6839298 秒');
});
test('official themes provide legible text and retain all contextual palette roles',()=>{
 const palettes=JSON.parse(readFileSync(new URL('../public/brand/palettes.json',import.meta.url)));
 const lum=hex=>{const c=hex.slice(1).match(/../g).map(s=>parseInt(s,16)/255).map(v=>v<=.04045?v/12.92:((v+.055)/1.055)**2.4);return .2126*c[0]+.7152*c[1]+.0722*c[2];};
 for(const p of palettes)for(const mode of ['light','dark']){
  const roles=themeRoles(p.colors,mode);
  for(const key of ['primary','secondary','accent','deep','surface','ink','card','muted','line','success','warning','danger','primaryOnLight','primaryOnDark','planetOnLight','planetOnDark'])assert.ok(roles[key]);
  const a=lum(roles.text),b=lum(roles.background);assert.ok((Math.max(a,b)+.05)/(Math.min(a,b)+.05)>=4.5);
  for(const key of ['text','uiMuted','uiPrimary','uiSecondary','uiSuccess','uiWarning','uiDanger'])for(const bg of ['background','panel']){
   const a=lum(roles[key]),b=lum(roles[bg]);assert.ok((Math.max(a,b)+.05)/(Math.min(a,b)+.05)>=4.5,`${p.name} ${mode} ${key} on ${bg}`);
  }
 }
});

import {languages,direction,normalizeLocale as normalize} from '../lib/presentation/core.mjs';
test('all 22 locales preserve placeholders, scientific examples and raw values',()=>{
 const load=locale=>JSON.parse(readFileSync(new URL('../lib/presentation/'+locale+'.json',import.meta.url)));
 const keys=Object.keys(load('zh-CN')).sort();
 assert.deepEqual(Object.keys(languages),'zh-CN zh-TW en ja ko es fr de it pt ru ar fa he hi id nl pl th tr uk vi'.split(' '));
 assert.equal(normalize('zh-Hant-HK'),'zh-TW');
 assert.equal(normalize('zh-Hans-TW'),'zh-CN');
 assert.equal(normalize('pt_BR'),'pt');
 assert.equal(normalize('../../fr'),'en');
 for(const locale of Object.keys(languages)){
  assert.equal(normalize(locale),locale);
  assert.equal(direction(locale),['ar','he','fa'].includes(locale)?'rtl':'ltr');
  if(locale==='en')continue;
  const catalog=load(locale);
  assert.deepEqual(Object.keys(catalog).sort(),keys);
  for(const key of keys){
   const value=catalog[key];
   assert.ok(value.trim(),locale+' '+key);
   const tokens=s=>(s.match(/\{[A-Za-z]+\}|400,000|2016|2017-01-01|J2000|PCK00011|NaifEt|TimeContext|ScientificContext/g)??[]).sort();
   assert.deepEqual(tokens(value),tokens(key),locale+' '+key);
  }
  assert.equal(translateText('Language',locale,catalog),catalog.Language);
  for(const raw of ['-0.000000001','536500868.6839298','2016-12-31T23:59:60.5Z','IAU_MOON'])assert.equal(translateText(raw,locale,catalog),raw);
 }
});
