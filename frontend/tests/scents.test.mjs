import test from 'node:test';
import assert from 'node:assert/strict';
import { readFileSync } from 'node:fs';
import { createRequire } from 'node:module';
import { runInThisContext } from 'node:vm';
import { URL, URLSearchParams } from 'node:url';
import React from 'react';
import { renderToStaticMarkup } from 'react-dom/server';
import ts from 'typescript';
import * as model from '../src/features/scents/model.ts';

const require = createRequire(import.meta.url);
const h = React.createElement;
function load(name, mocks) {
  const source = readFileSync(new URL('../src/features/scents/' + name, import.meta.url), 'utf8');
  const { outputText } = ts.transpileModule(source, { compilerOptions: {
    module:ts.ModuleKind.CommonJS, jsx:ts.JsxEmit.ReactJSX, esModuleInterop:true, target:ts.ScriptTarget.ES2022,
  } });
  const module = { exports:{} };
  runInThisContext('(function(require,module,exports){' + outputText + '\n})')(
    key => Object.hasOwn(mocks,key) ? mocks[key] : require(key), module, module.exports);
  return module.exports;
}
const Link = ({ children, to }) => h('a',{href:to},children);
const icons = Object.fromEntries(['ArrowRight','Fire','Snowflake','ImageSquare','CalendarBlank','Heart','MoonStars','Sparkle','List']
  .map(name => [name, () => h('svg',{'aria-hidden':true})]));
const motion = { span:({children, className, style}) => h('span',{className,style},children),
  div:({children,className}) => h('div',{className},children) };
const presentation = load('presentation.tsx', {
  '@phosphor-icons/react':icons,
  './model':model, 'react-router':{Link}, 'motion/react':{motion,useReducedMotion:() => true},
  '../../components/motion/patterns':{ease:[],timing:{button:.18}},
});
let state;
let params = new URLSearchParams();
const pages = load('PublicPages.tsx', {
  '@phosphor-icons/react':icons,
  '../../components/ui/content':{Skeleton:() => h('div')},
  './model':model, './presentation':presentation, '../../styles/scents.css':{},
  'react-router':{Link,NavLink:Link,useLocation:() => ({pathname:'/scents'}),useParams:() => ({slug:'test'}),
    useSearchParams:() => [params,() => {}]},
  '@tanstack/react-query':{useQuery:() => state},
  'motion/react':{motion,useReducedMotion:() => true},
  '../../components/motion/patterns':{ease:[],timing:{button:.18}},
  '../../components/layout/BrandLogo':{BrandLogo:() => h('img',{alt:'HSI'})},
  '../../app/theme':{ThemeControl:() => h('button',null,'Theme')},
  '../business/api':{request:() => {}},
});
const scent = { slug:'test',name:'Test scent',volumeMl:50,sellingPrice:'320.00',shortDescription:'Short',
  description:'Full description',scentProfile:'Fresh',weatherRating:3,isFeatured:true,availability:'available',
  imageUrl:'/api/v1/public/scents/test/image',inquiryUrl:'https://m.me/hsi',mainNotes:['Apple','Sage'],bestFor:['everyday'] };
const render = component => renderToStaticMarkup(h(component));

test('public cards and details show the same verified notes, price and weather', () => {
  assert.equal(model.scentSchema.parse(scent).slug,'test');
  const card = renderToStaticMarkup(h(presentation.ScentCard,{scent}));
  for (const value of ['Test scent','Apple · Sage','Everyday','Versatile','₱320.00','/scents/test']) assert.ok(card.includes(value));
  const detail = renderToStaticMarkup(h(presentation.ScentPresentation,{scent}));
  assert.match(detail,/Inquire on Messenger/);
  assert.match(detail,/Weather suitability 3 of 5, Versatile/);
  const preview = renderToStaticMarkup(h(presentation.ScentPresentation,{scent,preview:true}));
  assert.match(preview,/Preview/); assert.doesNotMatch(preview,/Inquire on Messenger/);
});
test('homepage, catalog and detail handle content and empty or error states', () => {
  state = {data:{items:[scent],total:1}};
  assert.match(render(pages.PublicHome),/Featured Scents/);
  params = new URLSearchParams({bestFor:'everyday',sort:'price_asc'});
  assert.match(render(pages.ScentCatalog),/Test scent/);
  state = {data:{scent,relatedScents:[scent]}};
  assert.match(render(pages.ScentDetail),/Similar Scents/);
  state = {data:{items:[],total:0}};
  assert.match(render(pages.ScentCatalog),/No scents match/);
  state = {isError:true,error:{},refetch(){}};
  assert.match(render(pages.ScentCatalog),/Unable to load scents/);
});
test('editor validation, URL filters and inquiry safety', () => {
  const draft = {...scent,slug:'Bad slug',mainNotes:[' Apple ','apple'],weatherRating:null};
  const errors = model.validateGuide(draft,true);
  assert.ok(errors.mainNotes); assert.ok(errors.weatherRating); assert.ok(errors.slug);
  assert.equal(model.catalogParams({search:'name',bestFor:'everyday',sort:'price_desc'}).toString(),'search=name&bestFor=everyday&sort=price_desc');
  assert.equal(model.safeInquiry('javascript:alert(1)'),null);
  assert.equal(model.safeInquiry('https://m.me.evil.test/hsi'),null);
  assert.equal(model.safeInquiry('https://m.me/hsi'),'https://m.me/hsi');
});
