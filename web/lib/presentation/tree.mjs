import {Children,cloneElement,isValidElement} from 'react';
import {translateText} from './core.mjs';

/** Translate only presentation nodes; preserve forms, code and raw result bytes. */
export function localizeTree(node,locale,messages={}) {
 if(typeof node==='string')return translateText(node,locale,messages);
 if(!isValidElement(node))return node;
 if(typeof node.type!=='string'&&typeof node.type!=='symbol')return node;
 if(['pre','code','textarea'].includes(String(node.type))||node.props['data-raw'])return node;
 const next={};
 for(const name of ['aria-label','title','placeholder','alt'])if(typeof node.props[name]==='string')next[name]=translateText(node.props[name],locale,messages);
 if(node.props.children!==undefined)next.children=Children.map(node.props.children,child=>localizeTree(child,locale,messages));
 return cloneElement(node,next);
}
