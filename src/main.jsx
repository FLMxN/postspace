import React, { useMemo, useState } from 'react'
import { createRoot } from 'react-dom/client'
import { ArrowDown, ArrowLeft, ArrowRight, ArrowUpRight, Bird, Check, ChevronRight, House, Compass, Crown, Dna, Handshake, Hourglass, Landmark, RotateCcw, SlidersHorizontal, Sparkles, Store, Swords, Telescope } from 'lucide-react'
import questionsEn from './questions.json'
import questionsRu from './questions.ru.json'
import { rustFigures, rustIdeas } from './rust-data.js'
import { downloadResultCard } from './card.js'
import './style.css'

const getStoredLang = () => {
  try {
    return localStorage.getItem('postspace-lang') === 'en' ? 'en' : 'ru'
  } catch {
    return 'ru'
  }
}

const axisData = [
  { en: ['Economy', 'Planning', 'Market'], ru: ['Экономика', 'План', 'Рынок'], color: '#f0a166', icons: [Landmark, Store] },
  { en: ['Autonomy', 'Regime', 'Liberty'], ru: ['Автономия', 'Режим', 'Свобода'], color: '#80a9ee', icons: [Crown, Bird] },
  { en: ['Progress', 'Tradition', 'Enhancement'], ru: ['Прогресс', 'Традиция', 'Улучшение'], color: '#bc91e9', icons: [Hourglass, Dna] },
  { en: ['Cosmism', 'Minimalism', 'Maximalism'], ru: ['Космизм', 'Минимализм', 'Максимализм'], color: '#a2a25d', icons: [House, Telescope] },
  { en: ['Exopolitics', 'Universalism', 'Particularism'], ru: ['Экзополитизм', 'Универсализм', 'Партикуляризм'], color: '#df8b6c', icons: [Handshake, Swords] },
]
const ui = {
  ru: {
    header: 'ПОЛИТИЧЕСКАЯ КАРТА', custom: 'Свой вектор', eyebrow: 'ИССЛЕДОВАНИЕ ВЗГЛЯДОВ',
    titleA: 'В каком', titleB: 'мире ты', titleC: 'хочешь жить?', lead: 'Политика — это не одна линия. Ответь на 80 вопросов и посмотри, как твои взгляды складываются в карту.',
    start: 'Пройти тест', duration: 'около 7 минут', questions: '80 вопросов', curiosity: 'Любопытство — хорошее начало.', philosophy: 'ФИЛОСОФИЯ', coordinates: 'В КООРДИНАТАХ', planet: 'ЛИЧНОЕ', political: 'ПОЛИТИЧЕСКОЕ', map: 'КАРТА ВАШИХ', beliefs: 'УБЕЖДЕНИЙ', axisCount: 'ПЯТЬ ОСЕЙ', more: '+ ещё одно измерение', flat: 'ИДЕИ НЕ ПОМЕЩАЮТСЯ НА ПЛОСКОСТИ',
    backHome: 'На главную', back: 'Назад', question: 'ВОПРОС', noRight: 'Здесь нет правильных ответов. Выбери вариант, который ближе всего к твоим взглядам.', yes: 'Да', agree: 'Скорее да', neutral: 'Нейтрально', no: 'Нет', disagree: 'Скорее нет', skip: 'Пропустить вопрос',
    result: 'ТВОЯ КАРТА ВЗГЛЯДОВ', point: 'Твоя точка', onMap: 'на карте.', resultLead: 'Профиль собран из пяти независимых координат. Это повод подумать, а не ярлык.', share: 'Скачать карточку', copied: 'Готово', ownVector: 'Свой вектор', resetVector: 'Сбросить к результату теста', axes: 'КООРДИНАТЫ', dimensions: 'Пять измерений', balanced: 'БАЛАНС', intersections: 'ПЕРЕСЕЧЕНИЯ', closeTo: 'Тебе близко', closeDesc: 'Идеи, с которыми пересекаются твои координаты.', empty: 'Профиль между течениями — любопытное место.', nearbyNote: 'Точного пересечения нет — показаны ближайшие течения.', disclaimer: 'Совпадения основаны на простых порогах и не являются точной классификацией.', thin: 'Часть измерений собрана по слишком малому числу ответов — ярлыки ниже ненадёжны.', neighbors: 'СОСЕДСТВО', figures: 'Близкие фигуры', figuresDesc: 'Похожие векторы среди публичных фигур.', complex: 'Политические взгляды сложнее любой карты.', restart: 'Начать заново', notScience: 'НЕ НАУЧНЫЙ ТЕСТ', footer: 'ИССЛЕДОВАНИЕ ПОЛИТИЧЕСКИХ ИДЕЙ', coordinate: 'Координата',
    library: 'БИБЛИОТЕКА', openLibrary: 'Все векторы', libFigures: 'фигур', libA: 'Все', libB: 'векторы', libraryLead: 'Полный список фигур и их координат. Нажми на строку, чтобы загрузить вектор в результат.', backToResult: 'К результату', libFigure: 'ФИГУРА И БЛИЖАИШИЙ ЯРЛЫК', libAxes: 'КООРДИНАТЫ', libClose: 'СХОДСТВО', libraryNote: 'Сходство — расстояние между профилями в пятимерном пространстве.',
  },
  en: {
    header: 'A MAP OF POLITICAL IDEAS', custom: 'Custom vector', eyebrow: 'A STUDY OF YOUR VIEWS',
    titleA: 'What is', titleB: 'your', titleC: 'ideal world?', lead: 'Politics is more than a single line. Answer 80 questions and see how your views take shape on a map.',
    start: 'Take the quiz', duration: 'about 7 minutes', questions: '80 questions', curiosity: 'Curiosity is a good place to start.', philosophy: 'PHILOSOPHY', coordinates: 'IN COORDINATES', planet: 'PERSONAL', political: 'POLITICAL', map: 'A MAP OF', beliefs: 'WHAT YOU BELIEVE', axisCount: 'FIVE AXES', more: '+ one more dimension', flat: 'IDEAS DO NOT FIT ON A FLAT PLANE',
    backHome: 'Home', back: 'Back', question: 'QUESTION', noRight: 'There are no right answers. Choose the option closest to what you think.', yes: 'Yes', agree: 'Generally agree', neutral: 'Not sure', no: 'No', disagree: 'Generally disagree', skip: 'Skip this question',
    result: 'YOUR MAP OF POLITICAL VIEWS', point: 'Your point', onMap: 'on the map.', resultLead: 'Your profile brings together five independent coordinates. It is a prompt for reflection, not a label.', share: 'Save card', copied: 'Saved', ownVector: 'Custom vector', resetVector: 'Reset to quiz result', axes: 'COORDINATES', dimensions: 'Five dimensions', balanced: 'BALANCE', intersections: 'INTERSECTIONS', closeTo: 'Close to you', closeDesc: 'Ideas intersecting with your coordinates.', empty: 'Your profile sits between currents — a curious place.', nearbyNote: 'No exact intersection — these are the nearest currents.', disclaimer: 'Matches are based on simple thresholds and are not a precise classification.', thin: 'Some axes rest on too few answers — the labels below are unreliable.', neighbors: 'NEIGHBORHOOD', figures: 'Close figures', figuresDesc: 'Similar vectors among public figures.', complex: 'Political views are more complex than any map.', restart: 'Start over', notScience: 'NOT A SCIENTIFIC TEST', footer: 'A STUDY OF POLITICAL IDEAS', coordinate: 'Coordinate',
    library: 'LIBRARY', openLibrary: 'All vectors', libFigures: 'figures', libA: 'All', libB: 'vectors', libraryLead: 'Every figure with its coordinates. Pick a row to load that vector into the result.', backToResult: 'Back to result', libFigure: 'FIGURE AND NEAREST LABEL', libAxes: 'COORDINATES', libClose: 'MATCH', libraryNote: 'Similarity is the distance between profiles in the five-dimensional space.',
  },
}
const figures = rustFigures.map(f => ({ ...f, ru: f.ru ?? f.name, en: f.name }))
const EPSILON = 1e-9
const MAX_MATCHES = 5
const conditionSlack = (v, [axis, absolute, op, threshold]) => {
  const value = absolute ? Math.abs(v[axis]) : v[axis]
  if (op === 'lt') return threshold - value - EPSILON
  if (op === 'le') return threshold - value
  if (op === 'gt') return value - threshold - EPSILON
  return value - threshold
}
const ideaMargin = (v, idea) => Math.min(...idea.conds.map(c => conditionSlack(v, c)))
// Mirrors Idea::log_specificity in src/ideas.rs: log volume of the box the
// conditions carve out of [-1, 1]^axes. Feeds rank as a discount on depth, as in src/ideas.rs.
const conditionFraction = ([, absolute, op, threshold]) => {
  const lower = op === 'lt' || op === 'le'
  if (absolute) return lower ? threshold : 1 - threshold
  return lower ? (1 + threshold) / 2 : (1 - threshold) / 2
}
const logSpecificity = idea => idea.conds
  .map(conditionFraction)
  .reduce((sum, fraction) => sum + (fraction <= 0 ? -Infinity : Math.log(fraction)), 0)
// Mirrors BREADTH_PENALTY in src/ideas.rs: depth inside the box outranks
// the box volume, so a tight label beats a roomy one it merely crosses.
const BREADTH_PENALTY = 0.02
const rankedIdeas = v => {
  const scored = rustIdeas
    .map(idea => {
      const margin = ideaMargin(v, idea)
      const specificity = logSpecificity(idea)
      return { ...idea, margin, specificity, score: margin - BREADTH_PENALTY * specificity }
    })
    .filter(idea => idea.margin >= 0)
    .sort((a, b) => b.score - a.score || a.specificity - b.specificity || a.name.localeCompare(b.name))
  const families = new Set(), picked = []
  for (const idea of scored) {
    if (families.has(idea.family)) continue
    families.add(idea.family)
    picked.push(idea)
    if (picked.length === MAX_MATCHES) break
  }
  return picked
}
const ideaDistance = (v, idea) => Math.sqrt(idea.conds.reduce((sum, [axis, absolute, op, threshold]) => {
  const value = absolute ? Math.abs(v[axis]) : v[axis]
  const gap = op === 'lt' || op === 'le' ? value - threshold : threshold - value
  return sum + Math.max(0, gap) ** 2
}, 0))
// Mirrors closest in src/ideas.rs: used only when no box contains the profile.
const MAX_NEARBY = 3
const closestIdeas = v => {
  const scored = rustIdeas
    .map(idea => ({ ...idea, distance: ideaDistance(v, idea), specificity: logSpecificity(idea) }))
    .sort((a, b) => a.distance - b.distance || a.specificity - b.specificity || a.name.localeCompare(b.name))
  const families = new Set(), picked = []
  for (const idea of scored) {
    if (families.has(idea.family)) continue
    families.add(idea.family)
    picked.push(idea)
    if (picked.length === MAX_NEARBY) break
  }
  return picked
}
const dot=(a,b)=>a.reduce((s,x,i)=>s+(x-b[i])**2,0)
const cosineSimilarity=(a,b)=>{const product=a.reduce((sum,x,i)=>sum+x*b[i],0);const normA=Math.sqrt(a.reduce((sum,x)=>sum+x*x,0));const normB=Math.sqrt(b.reduce((sum,x)=>sum+x*x,0));return normA*normB===0?0:product/(normA*normB)}

const Pole=({icon:Icon,right,children})=><span className={right?"axis-pole axis-pole-right":"axis-pole"}><Icon size={11} strokeWidth={1.7}/>{children}</span>

function App() {
  const [lang,setLang]=useState(getStoredLang)
  const [screen,setScreen]=useState('home'),[answers,setAnswers]=useState({}),[index,setIndex]=useState(0)
  const [vector,setVector]=useState(null),[custom,setCustom]=useState(false),[copied,setCopied]=useState(false)
  const t=ui[lang], axes=axisData.map(a=>({name:a[lang][0],left:a[lang][1],right:a[lang][2],en:a.en[0],icons:a.icons}))
  document.documentElement.lang=lang
  document.title=lang==='ru'?'Postspace — карта взглядов':'Postspace — map your views'
  const questions=lang==='ru'?questionsRu:questionsEn
  const result=useMemo(()=>vector??axisData.map((_,ai)=>{let score=0,count=0;questionsEn.forEach((q,i)=>{if(q.axis===ai&&answers[i]!==undefined){score+=answers[i]*q.pole;count++}});return count?Math.max(-1,Math.min(1,score/count)):0}),[vector,answers])
  // Mirror of LOW_CONFIDENCE_ITEMS in src/main.rs: one answer moves an axis by 1/16.
  const answeredPerAxis=axisData.map((_,ai)=>questionsEn.reduce((n,q,i)=>n+(q.axis===ai&&answers[i]!==undefined?1:0),0))
  const thin=!custom&&answeredPerAxis.some(c=>c<4)
  const matches=useMemo(()=>rankedIdeas(result),[result])
  const nearby=useMemo(()=>matches.length?[]:closestIdeas(result),[result,matches.length])
  const nearest=useMemo(()=>figures.map(f=>{const closeness=Math.max(0,Math.min(1,1-Math.sqrt(dot(result,f.v))/(2*Math.sqrt(result.length))));return {...f,similarity:Math.round(closeness*100),heading:cosineSimilarity(result,f.v)}}).sort((a,b)=>b.similarity-a.similarity||b.heading-a.heading).slice(0,5),[result])
  const libraryRows=useMemo(()=>figures.map(f=>{const c=Math.max(0,Math.min(1,1-Math.sqrt(dot(result,f.v))/(2*Math.sqrt(result.length))));const l=rankedIdeas(f.v)[0];return {...f,similarity:Math.round(c*100),heading:cosineSimilarity(result,f.v),label:l?(lang==='ru'?l.ru:l.name):''}}).sort((a,b)=>b.similarity-a.similarity||b.heading-a.heading),[result,lang])
  const loadFigure=v=>{setVector([...v]);setCustom(!0);setScreen("result")}
  const switchLanguage=()=>{const next=lang==='ru'?'en':'ru';setLang(next);try{localStorage.setItem('postspace-lang',next)}catch{};document.documentElement.lang=next}
  const answer=value=>{const next={...answers,[index]:value};setAnswers(next);if(index<questions.length-1)setIndex(index+1);else{setVector(null);setScreen('result')}}
  const skip=()=>{const next={...answers};delete next[index];setAnswers(next);if(index<questions.length-1)setIndex(index+1);else{setVector(null);setScreen('result')}}
  const begin=()=>{setAnswers({});setIndex(0);setVector(null);setScreen('quiz')}
  const reset=()=>{setScreen('home');setAnswers({});setIndex(0);setVector(null);setCustom(false)}
  const setCoordinate=(i,val)=>{const next=[...result];next[i]=Number(val);setVector(next)}
  const cardIndex=useMemo(()=>Math.floor(Math.random()*899)+100,[])
  const cardStamp=new Date().toLocaleDateString(lang==='ru'?'ru-RU':'en-GB')+' · '+new Date().toLocaleTimeString(lang==='ru'?'ru-RU':'en-GB',{hour:'2-digit',minute:'2-digit'})
  const saveCard=async()=>{
    const ideas=matches.length?matches:nearby
    try{
      await downloadResultCard({
        kicker: t.result,
        headline: t.point, headlineAlt: t.onMap,
        token: '№ '+cardIndex,
        stamp: cardStamp,
        headings: {axes:'01 / '+t.axes, ideas:'02 / '+t.intersections, figures:'03 / '+t.neighbors},
        axes: axes.map((a,i)=>({name:a.name, left:a.left, right:a.right, value:result[i]})),
        ideas: ideas.slice(0,6).map(idea=>lang==='ru'?idea.ru:idea.name),
        ideasNote: matches.length?t.disclaimer:t.nearbyNote,
        figures: nearest.map(f=>({name:f[lang], similarity:f.similarity})),
        note: t.resultLead,
        filename: 'postspace-'+lang+'-'+cardIndex+'.png',
      })
      setCopied(true)
      setTimeout(()=>setCopied(false),1800)
    }catch(error){
      console.error(error)
    }
  }

  return <div className="app-shell">
    <header className="topbar"><a className="brand" href="#" onClick={e=>{e.preventDefault();reset()}}><img src="./icon.png"/><span>postspace<span className="brand-dot">.</span></span></a><div className="header-note"><span className="live-dot"/> {t.header} <span className="header-divider">/</span> 01</div><div className="header-actions"><button className="lang-switch" onClick={switchLanguage} aria-label="Switch language"><span className={lang==='ru'?'active':''}>RU</span><span className="lang-divider">/</span><span className={lang==='en'?'active':''}>EN</span></button><button className="top-link" onClick={()=>{setCustom(true);setScreen('result')}}><SlidersHorizontal size={15}/> {t.custom}</button></div></header>
    {screen==='home'&&<main className="home"><div className="home-copy"><div className="eyebrow"><span className="eyebrow-line"/> {t.eyebrow} <span className="eyebrow-index">№ 001</span></div><h1>{t.titleA}<br/>{t.titleB} <span>{t.titleC}</span></h1><p className="lede">{t.lead}</p><div className="home-actions"><button className="primary-button" onClick={begin}>{t.start} <ArrowRight size={17}/></button><div className="duration"><span>◷</span> {t.duration} <span className="duration-sep">·</span> {t.questions}</div></div><div className="home-foot"><div className="avatar-stack"><span>m</span><span>↗</span><span>◌</span></div><span>{t.curiosity}</span></div></div><div className="hero-art"><div className="art-label art-label-top">{t.philosophy}<br/>{t.coordinates}</div><div className="orbit orbit-one"/><div className="orbit orbit-two"/><div className="orbit orbit-three"/><div className="orbital-cross cross-a"/><div className="orbital-cross cross-b"/><div className="planet"><div className="planet-core"/><div className="planet-ring"/></div><span className="planet-moon moon-a"/><span className="planet-moon moon-b"/><span className="planet-moon moon-c"/><span className="planet-label">{t.planet}<br/>{t.political}</span><div className="art-label art-label-bottom">{t.map}<br/>{t.beliefs} <ArrowUpRight size={13}/></div><div className="art-coordinates">55° 45' 07.8" N<br/>37° 37' 03.6" E</div></div><section className="axis-preview"><span className="preview-label">{t.axisCount}</span>{axes.slice(0,4).map((a,i)=><div className="preview-axis" key={a.en}><span>{a.name}</span><div className="preview-track"><i style={{left:`${31+i*11}%`,background:i%2===0?'var(--positive)':'var(--negative)'}}/></div></div>)}<div className="preview-more">{t.more} <ArrowDown size={13}/></div></section><div className="home-caption"><span>01 — 05</span><span>{t.flat}</span><span>POSTSPACE © 2025</span></div></main>}
    {screen==='quiz'&&<main className="quiz-wrap"><div className="quiz-top"><button className="back-button" onClick={()=>index===0?setScreen('home'):setIndex(index-1)}><ArrowLeft size={15}/> {index===0?t.backHome:t.back}</button><span>{t.question} <b>{String(index+1).padStart(2,'0')}</b> <i>/ 80</i></span><span className="quiz-axis"><Pole icon={axes[questionsEn[index].axis].icons[0]}/> {axes[questionsEn[index].axis].name.toUpperCase()} <Pole icon={axes[questionsEn[index].axis].icons[1]}/></span></div><div className="progress-track"><i style={{width:`${((index+1)/questions.length)*100}%`}}/></div><div className="question-card"><div className="question-meta"><span className="question-number">{String(questionsEn[index].axis+1).padStart(2,'0')}</span><span className="eyebrow">{axes[questionsEn[index].axis].name} <span className="header-divider">/</span> {axes[questionsEn[index].axis].en}</span></div><h2>{lang==='ru'?questionsRu[index]:questionsEn[index].text}</h2><p className="question-hint">{t.noRight}</p><div className="answer-list">{[[1,t.yes],[0.5,t.agree],[0,t.neutral],[-0.5,t.disagree],[-1,t.no]].map(([v,title])=><button key={v} className="answer-option" onClick={()=>answer(v)}><span className="answer-symbol">{v===1?'+':v===-1?'−':v===0?'·':v>0?'½':'−½'}</span><span className="answer-copy"><b>{title}</b></span><ChevronRight size={17}/></button>)}</div><button className="skip-button" onClick={skip}>{t.skip}</button><div className="quiz-bottom"><span><Compass size={14}/> {t.private}</span><span>{Object.keys(answers).length} / 80 {t.answers}</span></div></div></main>}
    {screen==='result'&&<main className="results-wrap"><div className="result-heading"><div><div className="eyebrow"><span className="eyebrow-line"/> {t.result} <span className="eyebrow-index">№ {cardIndex}</span></div><h1>{t.point}<br/><span>{t.onMap}</span></h1><p>{t.resultLead}</p></div><button className="share-button" onClick={saveCard}>{copied?<Check size={16}/>:<ArrowDown size={16}/>} {copied?t.copied:t.share}</button></div>{custom&&<div className="custom-note"><SlidersHorizontal size={15}/> {t.ownVector}<button onClick={()=>{setCustom(false);setVector(null)}}>{t.resetVector}</button></div>}<div className="results-grid"><section className="panel axis-panel"><div className="panel-heading"><div><span className="panel-kicker">01 / {t.axes}</span><h2>{t.dimensions}</h2></div><Sparkles size={16}/></div><div className="axis-list">{axes.map((a,i)=><div className="axis-row" key={a.en}><div className="axis-name"><b>{a.name}</b><span>{a.en}</span><strong style={{color:result[i]>=0?'var(--positive)':'var(--negative)'}}>{result[i]>0?'+':''}{result[i].toFixed(2)}</strong></div>{custom&&<input aria-label={`${t.coordinate}: ${a.name}`} className="range" type="range" min="-1" max="1" step=".01" value={result[i]} onChange={e=>setCoordinate(i,e.target.value)} style={{'--range-color':result[i]>=0?'var(--positive)':'var(--negative)'}}/>}<div className="axis-line"><Pole icon={a.icons[0]}>{a.left}</Pole><div className="axis-track"><i className="axis-mid"/><i className="axis-point" style={{left:`${(result[i]+1)*50}%`,background:result[i]>=0?'var(--positive)':'var(--negative)'}}/></div><Pole icon={a.icons[1]} right>{a.right}</Pole></div></div>)}</div><div className="panel-foot"><span>−1.0</span><span>{t.balanced}</span><span>+1.0</span></div></section><aside className="side-column"><section className="panel match-panel"><div className="panel-heading"><div><span className="panel-kicker">02 / {t.intersections}</span><h2>{t.closeTo}</h2></div><span className="match-count">{(matches.length||nearby.length).toString().padStart(2,'0')}</span></div><p className="panel-description">{t.closeDesc}</p><div className="tag-list">{matches.length?matches.map(idea=><span className="idea-tag" key={idea.name}>{lang==='ru'?idea.ru:idea.name}<ArrowUpRight size={12}/></span>):nearby.length?nearby.map(idea=><span className="idea-tag near" key={idea.name}>≈ {lang==='ru'?idea.ru:idea.name}</span>):<span className="empty-match">{t.empty}</span>}</div><div className="disclaimer">{thin?t.thin:matches.length?t.disclaimer:t.nearbyNote}</div></section><section className="panel figures-panel"><div className="panel-heading"><div><span className="panel-kicker">03 / {t.neighbors}</span><h2>{t.figures}</h2></div><button className="panel-go" onClick={()=>setScreen('library')} title={t.openLibrary} aria-label={t.openLibrary}><ArrowUpRight size={15}/></button></div><p className="panel-description">{t.figuresDesc}</p><div className="figure-list">{nearest.map((f,i)=><div className="figure-row" key={f.en}><span className="figure-rank">0{i+1}</span><span className="figure-name">{f[lang]}</span><span className="figure-meter"><i style={{width:`${f.similarity}%`}}/></span><b>{f.similarity}%</b></div>)}</div></section></aside></div><div className="result-bottom"><div><span className="result-star">✳</span> {t.complex}</div><button onClick={reset}><RotateCcw size={14}/> {t.restart}</button></div></main>}
    {screen==='library'&&<main className="results-wrap library-wrap">        <div className="library-head">
        <div>
        <div className="eyebrow"><span className="eyebrow-line"/> {t.library}</div>
        <h1>{t.libA}<br/><span>{t.libB}</span></h1>
        <p>{t.libraryLead}</p>
        </div>
        <button className="library-back" onClick={()=>setScreen("result")}><ArrowLeft size={14}/> {t.backToResult}</button>
        </div>
        <section className="panel library-panel">
        <div className="panel-heading"><div><span className="panel-kicker">04 / {t.library}</span><h2>{String(libraryRows.length).padStart(2,"0")} {t.libFigures}</h2></div><Compass size={16}/></div>
        <div className="library-cols"><span/><span>{t.libFigure}</span><span>{t.libAxes}</span><span>{t.libClose}</span></div>
        <div className="library-list">
        {libraryRows.map((f,i)=><button className="library-row" key={f.en} onClick={()=>loadFigure(f.v)}>
        <span className="lib-rank">{String(i+1).padStart(2,"0")}</span>
        <span className="lib-name"><b>{f[lang]}</b><i>{f.label}</i></span>
        <span className="lib-axes">{f.v.map((v,ai)=><span className="lib-axis" key={ai}><i style={{left:((v+1)*50).toFixed(1)+"%",background:v>=0?"var(--positive)":"var(--negative)"}}/></span>)}</span>
        <span className="lib-score">{f.similarity}%</span>
        </button>)}
        </div>
        <p className="library-note">{t.libraryNote}</p>
        </section></main>}
    <footer className="site-footer"><span>POSTSPACE — {t.footer}</span><span>{t.notScience} <i>·</i></span></footer>
  </div>
}

const root = document.getElementById('root')
if (!root) {
  throw new Error('Root element #root not found')
}
createRoot(root).render(<React.StrictMode><App/></React.StrictMode>)
