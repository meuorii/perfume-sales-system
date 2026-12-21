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
import { isHeroScrolled, isPublicHeroRoute } from '../src/features/scents/publicNavigation.ts';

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
const icons = Object.fromEntries(['ArrowLeft','ArrowRight','Fire','Snowflake','ImageSquare','CalendarBlank','Heart','MoonStars','Sparkle','List','X','MagnifyingGlass','SlidersHorizontal','ChatCircle']
  .map(name => [name, () => h('svg',{'aria-hidden':true})]));
const motion = { span:({children, className, style}) => h('span',{className,style},children),
  div:({children,className}) => h('div',{className},children),
  ...Object.fromEntries(['p','h1','section','nav'].map(tag => [tag,({children,className}) => h(tag,{className},children)])) };
const NavLink = ({children,to}) => h('a',{href:to},typeof children === 'function' ? children({isActive:to === '/'}) : children);
const presentation = load('presentation.tsx', {
  '@phosphor-icons/react':icons,
  './model':model, 'react-router':{Link}, 'motion/react':{motion,useReducedMotion:() => true},
  '../../components/motion/patterns':{ease:[],timing:{button:.18}},
});
let state;
let params = new URLSearchParams();
let pathname = '/scents';
let heroEnabled;
let scrolled = false;
let queryKeys = [];
const pages = load('PublicPages.tsx', {
  '@phosphor-icons/react':icons,
  '../../components/ui/content':{Skeleton:() => h('div')},
  './model':model, './presentation':presentation, '../../styles/scents.css':{}, '../../styles/public-scents.css':{},
  './publicNavigation':{isPublicHeroRoute,useHeroScroll:enabled => {heroEnabled=enabled; return scrolled;}},
  'react-router':{Link,NavLink,useLocation:() => ({pathname}),useNavigationType:() => 'POP',useParams:() => ({slug:'test'}),
    useSearchParams:() => [params,() => {}]},
  '@tanstack/react-query':{useQuery:({queryKey}) => {queryKeys.push(queryKey); return state;}},
  'motion/react':{motion,AnimatePresence:({children}) => children,useReducedMotion:() => true},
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
  for (const value of ['Test scent','Apple · Sage','50 mL','₱320.00','/scents/test']) assert.ok(card.includes(value));
  const detail = renderToStaticMarkup(h(presentation.ScentPresentation,{scent}));
  assert.match(detail,/Inquire on Messenger/);
  assert.match(detail,/Weather suitability 3 of 5, Versatile/);
  assert.match(detail,/Everyday/);
  const preview = renderToStaticMarkup(h(presentation.ScentPresentation,{scent,preview:true}));
  assert.match(preview,/Preview/); assert.doesNotMatch(preview,/Inquire on Messenger/);
});
test('homepage, catalog and detail handle content and empty or error states', () => {
  state = {data:{items:[scent],total:1}};
  assert.match(render(pages.PublicHome),/Featured Fragrances/);
  params = new URLSearchParams({bestFor:'everyday',sort:'price_asc'});
  assert.match(render(pages.ScentCatalog),/Test scent/);
  state = {data:{scent,relatedScents:[scent]}};
  assert.match(render(pages.ScentDetail),/Similar Fragrances/);
  state = {data:{items:[],total:0}};
  assert.match(render(pages.ScentCatalog),/No fragrances found/);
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

test('campaign hero has an independent image and a graceful missing-asset fallback', () => {
  const hero = renderToStaticMarkup(h(pages.PublicHero));
  assert.match(hero,/hsi-forest-hero.webp/);
  assert.match(hero,/Find your signature scent/);
  const fallback = renderToStaticMarkup(h(pages.PublicHero,{asset:null}));
  assert.match(fallback,/Find your signature scent/);
  assert.doesNotMatch(fallback,/<img/);
});

test('stock, price, volume and preview are rendered from the supplied scent', () => {
  const card = renderToStaticMarkup(h(presentation.ScentCard,{scent:{...scent,availability:'out_of_stock'},preview:true}));
  for (const value of ['Out of stock','50 mL','₱320.00','Apple · Sage']) assert.ok(card.includes(value));
  assert.doesNotMatch(card,/View fragrance/);
  assert.doesNotMatch(renderToStaticMarkup(h(presentation.Inquiry,{scent:{...scent,inquiryUrl:'https://evil.test/'}})),/href=/);
});

test('detail supports loading and not found states', () => {
  state = {isPending:true};
  assert.match(render(pages.ScentDetail),/Loading scents/);
  state = {isError:true,error:Object.assign(new Error('Not found'),{status:404})};
  assert.match(render(pages.ScentDetail),/Scent not found/);
});

test('catalog retains supported filters and omits defaults', () => {
  assert.equal(model.catalogParams({search:'Y EDP',bestFor:'date-night',availability:'out_of_stock',sort:'price_desc',page:'2'}).toString(),
    'search=Y+EDP&bestFor=date-night&availability=out_of_stock&sort=price_desc&page=2');
  assert.equal(model.catalogParams({bestFor:'',availability:'all',sort:'name',page:'1'}).toString(),'');
  params = new URLSearchParams({featured:'true',bestFor:'date-night'});
  state = {data:{items:[],total:0}};
  const html = render(pages.ScentCatalog);
  assert.match(html,/Featured Scents/);
  assert.match(html,/Date Night/);
  assert.match(html,/Clear filters/);
});

test('weather motion is immediate for reduced-motion users', () => {
  let indicator;
  const reducedPresentation = load('presentation.tsx', {
    '@phosphor-icons/react':icons, './model':model, 'react-router':{Link},
    'motion/react':{useReducedMotion:() => true, motion:{span:props => {
      indicator = props;
      return h('span', {className:props.className});
    }}},
    '../../components/motion/patterns':{ease:[],timing:{button:.18}},
  });
  const html = renderToStaticMarkup(h(reducedPresentation.WeatherMeter,{rating:5}));
  assert.match(html,/Hot Weather/);
  assert.equal(indicator.transition.duration,0);
  assert.equal(indicator.animate.left,'100%');
});

test('featured collection uses its actual item count for composition', () => {
  const html = renderToStaticMarkup(h(presentation.ScentCardGrid,{
    featured:true,scents:[scent,{...scent,slug:'second'},{...scent,slug:'third'}],
  }));
  assert.match(html,/lg:grid-cols-3/);
  assert.match(html,/data-count="3"/);
});

test('hero navigation changes surface after the scroll threshold', () => {
  assert.equal(isHeroScrolled(0),false);
  assert.equal(isHeroScrolled(32),false);
  assert.equal(isHeroScrolled(33),true);
});

test('footer links lead to the collection and omit owner sign in', () => {
  state = {data:{inquiryUrl:'https://m.me/hsi'}};
  const html = renderToStaticMarkup(h(pages.PublicShell,null,h('p',null,'Content')));
  assert.match(html,/Fragrance Collection/);
  assert.doesNotMatch(html.slice(html.indexOf('<footer')),/Contact|m.me\/hsi/);
  assert.doesNotMatch(html,/Owner sign in|\/login/);
  assert.match(html,/Open navigation/);
});

test('collection hero uses the graphite asset, shared copy and an in-page action', () => {
  const png = readFileSync(new URL('../public/scents-collection-available.png',import.meta.url));
  assert.equal(png.toString('hex',0,8),'89504e470d0a1a0a');
  assert.equal(png.readUInt32BE(16),1672);
  assert.equal(png.readUInt32BE(20),941);
  const hero = renderToStaticMarkup(h(pages.PublicHero,{variant:'collection'}));
  assert.match(hero,/src="\/scents-collection-available.png"/);
  assert.match(hero,/alt="HSI Motivational perfume on a graphite background"/);
  assert.match(hero,/Explore the Collection/);
  assert.match(hero,/href="#collection-results"/);
  assert.match(hero,/Browse Collection/);
  assert.equal((hero.match(/<h1/g) ?? []).length,1);
  const featured = renderToStaticMarkup(h(pages.PublicHero,{variant:'collection',featured:true}));
  assert.match(featured,/Featured Scents/);
  const fallback = renderToStaticMarkup(h(pages.PublicHero,{variant:'collection',asset:null}));
  assert.doesNotMatch(fallback,/<img/);
  assert.match(fallback,/Explore the Collection/);
  assert.match(fallback,/href="#collection-results"/);
  assert.match(renderToStaticMarkup(h(pages.PublicHero)),/hsi-forest-hero.webp/);
});

test('collection results retain the same explicit tracks for every result count', () => {
  for (const count of [1,2,3,4,8]) {
    const scents = Array.from({length:count},(_,i) => ({...scent,slug:'scent-' + i}));
    const html = renderToStaticMarkup(h(presentation.ScentCardGrid,{scents}));
    assert.match(html,/grid-cols-1/);
    assert.match(html,/min-\[560px\]:grid-cols-2/);
    assert.match(html,/lg:grid-cols-3 xl:grid-cols-4/);
    assert.doesNotMatch(html,/max-w-sm/);
    assert.match(html,new RegExp('data-count="' + count + '"'));
  }
  const featured = renderToStaticMarkup(h(presentation.ScentCardGrid,{
    featured:true,scents:[scent,{...scent,slug:'second'},{...scent,slug:'third'}],
  }));
  assert.match(featured,/lg:grid-cols-3/);
  assert.doesNotMatch(featured,/xl:grid-cols-4/);
});

test('only home and collection use hero navigation, with a solid surface after scrolling', () => {
  state = {data:{inquiryUrl:null}};
  for (const path of ['/','/scents','/scents/','/scents/test','/login']) {
    pathname = path;
    scrolled = false;
    const html = render(pages.PublicShell);
    const expected = path === '/' || path === '/scents' || path === '/scents/';
    assert.equal(isPublicHeroRoute(path),expected);
    assert.equal(heroEnabled,expected);
    assert.equal(html.includes('lg:bg-transparent'),expected);
    scrolled = true;
    assert.doesNotMatch(render(pages.PublicShell),/lg:bg-transparent/);
  }
  pathname = '/scents';
  scrolled = false;
});

test('filter changes retain selections and reset pagination, and catalog queries preserve searches', () => {
  const original = new URLSearchParams('featured=true&bestFor=formal-events&page=2');
  const sorted = model.updateCatalogParams(original,'sort','price_asc');
  assert.equal(sorted.toString(),'featured=true&bestFor=formal-events&sort=price_asc');
  assert.equal(original.get('page'),'2');
  assert.equal(model.updateCatalogParams(sorted,'bestFor','').has('bestFor'),false);
  assert.equal(model.updateCatalogParams(sorted,'sort','name').has('sort'),false);
  assert.equal(model.updateCatalogParams(sorted,'page','3').get('page'),'3');
  for (const search of [
    'bestFor=formal-events','availability=out_of_stock','search=Erba',
    'search=missing','sort=price_asc&page=2','featured=true','',
  ]) {
    params = new URLSearchParams(search);
    state = {data:{items:search === 'search=missing' ? [] : [scent],total:search === 'search=missing' ? 0 : 1}};
    queryKeys = [];
    const html = render(pages.ScentCatalog);
    const query = new URLSearchParams(queryKeys.find(key => key[0] === 'public-scents')[1]);
    for (const [key,value] of params) assert.equal(query.get(key),value);
    assert.match(html,/id="collection-results"/);
    if (search === 'search=missing') assert.match(html,/No fragrances found/);
    else assert.match(html,/Test scent/);
  }
  params = new URLSearchParams();
});
