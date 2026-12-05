// Result card: draws the three result containers on a canvas and downloads a PNG.
import { iconNodes } from './icons.js'
const W = 1080
const PAD = 56
const SCALE = 2
const BG = '#ffffff'
const INK = '#1b1024'
const PANEL = '#7b1fa2'
const TEXT = '#ffffff'
const MUTED = '#7a6390'
const PANEL_MUTED = '#e9d6f8'
const POSITIVE = '#d52b1e'
const NEGATIVE = '#4a148c'
const PILL_BG = '#f4ebfd'
const PILL_INK = '#4a148c'
const LINE = '#e6d9f5'
const PANEL_LINE = 'rgba(255,255,255,.17)'
const MONO = "'Geist Mono', monospace"
const FONT = "'Geist', sans-serif"
const RADIUS = 22
const PILL_RADIUS = 17
const SITE = 'flmxn.github.io/postspace'

const font = (size, weight = 400) => `${weight} ${size}px ${FONT}`
const monoFont = (size, weight = 500) => `${weight} ${size}px ${MONO}`

const FONT_SPECS = ['400 19px Geist', '500 24px Geist', '600 50px Geist', '400 18px "Geist Mono"', '500 19px "Geist Mono"']

export async function ensureFonts() {
  if (!document.fonts) return
  try {
    await Promise.all(FONT_SPECS.map(spec => document.fonts.load(spec)))
  } catch (error) {
    console.warn('result card: fonts unavailable', error)
  }
}

export function wrapText(ctx, text, maxWidth) {
  const words = String(text).split(' ')
  const lines = []
  let line = ''
  for (const word of words) {
    const next = line ? `${line} ${word}` : word
    if (line && ctx.measureText(next).width > maxWidth) {
      lines.push(line)
      line = word
    } else {
      line = next
    }
  }
  if (line) lines.push(line)
  return lines
}

export function clipText(ctx, text, maxWidth) {
  const value = String(text)
  if (ctx.measureText(value).width <= maxWidth) return value
  let cut = value
  while (cut.length > 1 && ctx.measureText(`${cut}...`).width > maxWidth) cut = cut.slice(0, -1)
  return `${cut}...`
}

export function roundRect(ctx, x, y, w, h, r) {
  if (ctx.roundRect) {
    ctx.beginPath()
    ctx.roundRect(x, y, w, h, r)
    return
  }
  ctx.beginPath()
  ctx.moveTo(x + r, y)
  ctx.arcTo(x + w, y, x + w, y + h, r)
  ctx.arcTo(x + w, y + h, x, y + h, r)
  ctx.arcTo(x, y + h, x, y, r)
  ctx.arcTo(x, y, x + w, y, r)
  ctx.closePath()
}

export function drawResultCard(data) {
  const base = document.createElement('canvas')
  base.width = W * SCALE
  base.height = 2400 * SCALE
  const ctx = base.getContext('2d')
  ctx.scale(SCALE, SCALE)
  ctx.textBaseline = 'top'
  ctx.fillStyle = BG
  ctx.fillRect(0, 0, W, 2400)

  const innerW = W - PAD * 2
  const contentX = PAD + 26
  const contentW = innerW - 52

  const fillPanel = (top, height) => {
    ctx.fillStyle = PANEL
    roundRect(ctx, PAD, top, innerW, height, RADIUS)
    ctx.fill()
  }

  let y = 56
  ctx.font = monoFont(19, 500)
  ctx.letterSpacing = '1px'
  ctx.fillStyle = MUTED
  ctx.fillText(data.kicker, PAD, y)
  ctx.textAlign = 'right'
  ctx.fillText(data.stamp, W - PAD, y)
  ctx.font = monoFont(16, 400)
  ctx.fillText(SITE, W - PAD, y + 24)
  ctx.letterSpacing = '0px' 
  ctx.textAlign = 'left' 
  y += 76
  ctx.font = font(50, 600)
  ctx.letterSpacing = '-4.2px'
  ctx.fillStyle = INK
  ctx.fillText(clipText(ctx, data.headline, innerW), PAD, y)
  y += 54
  ctx.font = font(50, 400)
  ctx.fillStyle = MUTED
  ctx.fillText(clipText(ctx, data.headlineAlt, innerW), PAD, y)
  ctx.letterSpacing = '0px'
  y += 64
  ctx.font = monoFont(18, 400)
  ctx.fillStyle = MUTED
  ctx.fillText(data.token, PAD, y)
  y += 42
  ctx.strokeStyle = LINE
  ctx.lineWidth = 1
  ctx.beginPath()
  ctx.moveTo(PAD, y + 0.5)
  ctx.lineTo(W - PAD, y + 0.5)
  ctx.stroke()
  y += 26

  const rowH = 104
  const axesH = 70 + data.axes.length * rowH
  fillPanel(y, axesH)
  ctx.font = monoFont(18, 500)
  ctx.letterSpacing = '1px'
  ctx.fillStyle = PANEL_MUTED
  ctx.fillText(data.headings.axes, contentX, y + 24)
  ctx.letterSpacing = '0px' 
  let ry = y + 60
  for (const axis of data.axes) {
    const value = Math.max(-1, Math.min(1, axis.value))
    const valueText = (value > 0 ? '+' : '') + value.toFixed(2)
    ctx.font = font(23, 500)
    const valueW = ctx.measureText(valueText).width
    ctx.font = font(26, 600)
    ctx.fillStyle = TEXT
    ctx.fillText(clipText(ctx, axis.name, contentW - valueW - 18), contentX, ry)
    ctx.font = font(23, 500)
    ctx.fillStyle = TEXT
    ctx.textAlign = 'right'
    ctx.fillText(valueText, contentX + contentW, ry)
    ctx.textAlign = 'left'
    const trackY = ry + 44
    const track = ctx.createLinearGradient(contentX, 0, contentX + contentW, 0)
    track.addColorStop(0, '#d7bcf0')
    track.addColorStop(0.5, '#efe4fb')
    track.addColorStop(1, '#f5c9c2')
    ctx.fillStyle = track
    ctx.fillRect(contentX, trackY, contentW, 6)
    const mid = contentX + contentW / 2
    ctx.fillStyle = '#b98fd6'
    ctx.fillRect(mid - 0.5, trackY - 6, 1, 18)
    const dotX = contentX + ((value + 1) / 2) * contentW
    ctx.beginPath()
    ctx.arc(dotX, trackY + 3, 7, 0, Math.PI * 2)
    ctx.fillStyle = value >= 0 ? POSITIVE : NEGATIVE
    ctx.fill()
    ctx.lineWidth = 2
    ctx.strokeStyle = PANEL
    ctx.stroke()
    const iconSize = 20
    const iconGap = 7
    const poleY = trackY + 16
    const iconY = poleY + 10 - iconSize / 2
    const [leftIcon, rightIcon] = axis.icons || []
    const lShift = leftIcon ? iconSize + iconGap : 0
    const rShift = rightIcon ? iconSize + iconGap : 0
    ctx.font = font(18)
    ctx.fillStyle = PANEL_MUTED
    ctx.fillText(clipText(ctx, axis.left, contentW / 2 - 14 - lShift), contentX + lShift, poleY)
    if (leftIcon) drawIcon(ctx, leftIcon, contentX, iconY, iconSize, '#e3c8fb')
    const rightText = clipText(ctx, axis.right, contentW / 2 - 14 - rShift)
    const rightW = ctx.measureText(rightText).width
    ctx.textAlign = 'right'
    ctx.fillText(rightText, contentX + contentW, poleY)
    if (rightIcon) drawIcon(ctx, rightIcon, contentX + contentW - rightW - iconGap - iconSize, iconY, iconSize, '#ffb1a8')
    ctx.textAlign = 'left'
    ry += rowH
  }

  y += axesH + 18

  ctx.font = font(24)
  const pills = data.ideas.map(text => ({ text, w: Math.min(contentW, ctx.measureText(text).width + 32) }))
  const rows = []
  let current = []
  let currentW = 0
  for (const pill of pills) {
    const extra = current.length ? 10 : 0
    if (current.length && currentW + extra + pill.w > contentW) {
      rows.push(current)
      current = [pill]
      currentW = pill.w
    } else {
      current.push(pill)
      currentW += extra + pill.w
    }
  }
  if (current.length) rows.push(current)
  const noteLines = data.ideasNote ? wrapText(ctx, data.ideasNote, contentW) : []
  const ideasH = 70 + rows.length * 46 + (noteLines.length ? noteLines.length * 26 + 20 : 0) + 14
  fillPanel(y, ideasH)
  ctx.font = monoFont(18, 500)
  ctx.letterSpacing = '1px'
  ctx.fillStyle = PANEL_MUTED
  ctx.fillText(data.headings.ideas, contentX, y + 24)
  ctx.letterSpacing = '0px' 
  let py = y + 58
  for (const row of rows) {
    let px = contentX
    for (const pill of row) {
      ctx.fillStyle = PILL_BG
      roundRect(ctx, px, py, pill.w, 34, PILL_RADIUS)
      ctx.fill()
      ctx.font = font(24)
      ctx.fillStyle = PILL_INK
      ctx.fillText(pill.text, px + 16, py + 6)
      px += pill.w + 10
    }
    py += 46
  }
  if (noteLines.length) {
    ctx.strokeStyle = PANEL_LINE
    ctx.lineWidth = 1
    ctx.beginPath()
    ctx.moveTo(contentX, py + 6.5)
    ctx.lineTo(contentX + contentW, py + 6.5)
    ctx.stroke()
    py += 20
    ctx.font = font(19)
    ctx.fillStyle = PANEL_MUTED
    for (const line of noteLines) {
      ctx.fillText(line, contentX, py + 2)
      py += 26
    }
  }
  y += ideasH + 18

  const figureRows = data.figures.slice(0, 5)
  const figuresH = 70 + figureRows.length * 56
  fillPanel(y, figuresH)
  ctx.font = monoFont(18, 500)
  ctx.letterSpacing = '1px'
  ctx.fillStyle = PANEL_MUTED
  ctx.fillText(data.headings.figures, contentX, y + 24)
  ctx.letterSpacing = '0px' 
  let fy = y + 56
  figureRows.forEach((figure, index) => {
    const scoreText = figure.similarity + '%'
    ctx.font = monoFont(18)
    ctx.fillStyle = PANEL_MUTED
    ctx.fillText(String(index + 1).padStart(2, '0'), contentX, fy + 2)
    ctx.font = font(20)
    const scoreW = ctx.measureText(scoreText).width
    ctx.font = font(22)
    ctx.fillStyle = TEXT
    ctx.fillText(clipText(ctx, figure.name, contentW - 34 - scoreW - 18), contentX + 34, fy)
    ctx.font = font(20)
    ctx.fillStyle = TEXT
    ctx.textAlign = 'right'
    ctx.fillText(scoreText, contentX + contentW, fy)
    ctx.textAlign = 'left'
    const meterY = fy + 34
    ctx.fillStyle = 'rgba(255,255,255,.2)'
    ctx.fillRect(contentX, meterY, contentW, 4)
    ctx.fillStyle = '#ffb1a8'
    ctx.fillRect(contentX, meterY, Math.max(4, (contentW * Math.min(100, figure.similarity)) / 100), 4)
    fy += 56
  })
  y += figuresH

  y += 26
  ctx.font = font(19)
  ctx.fillStyle = MUTED
  for (const line of wrapText(ctx, data.note, innerW)) {
    ctx.fillText(line, PAD, y)
    y += 26
  }

  const height = Math.ceil(y + 40)
  const out = document.createElement('canvas')
  out.width = W * SCALE
  out.height = height * SCALE
  const octx = out.getContext('2d')
  octx.drawImage(base, 0, 0, out.width, out.height, 0, 0, out.width, out.height)
  return out
}

export async function downloadResultCard(data) {
  await ensureFonts()
  const canvas = drawResultCard(data)
  const blob = await new Promise(resolve => canvas.toBlob(resolve, 'image/png'))
  if (!blob) throw new Error('card rendering failed')
  const url = URL.createObjectURL(blob)
  const link = document.createElement('a')
  link.href = url
  link.download = data.filename
  document.body.appendChild(link)
  link.click()
  link.remove()
  setTimeout(() => URL.revokeObjectURL(url), 5000)
  return canvas
}

export function drawIcon(ctx, key, x, y, size, color) {
  const nodes = iconNodes[key]
  if (!nodes) return
  const k = size / 24
  ctx.save()
  ctx.translate(x, y)
  ctx.scale(k, k)
  ctx.strokeStyle = color
  ctx.lineWidth = 2
  ctx.lineCap = 'round'
  ctx.lineJoin = 'round'
  ctx.beginPath()
  for (const [tag, a] of nodes) {
    if (tag === 'line') {
      ctx.moveTo(+a.x1, +a.y1)
      ctx.lineTo(+a.x2, +a.y2)
    } else if (tag === 'circle') {
      ctx.moveTo(+a.cx + +a.r, +a.cy)
      ctx.arc(+a.cx, +a.cy, +a.r, 0, Math.PI * 2)
    } else if (tag === 'ellipse') {
      ctx.ellipse(+a.cx, +a.cy, +a.rx, +a.ry, 0, 0, Math.PI * 2)
    } else if (tag === 'polyline' || tag === 'polygon') {
      const pts = a.points.trim().split(/[\s,]+/).map(Number)
      ctx.moveTo(pts[0], pts[1])
      for (let i = 2; i < pts.length; i += 2) ctx.lineTo(pts[i], pts[i + 1])
      if (tag === 'polygon') ctx.closePath()
    } else if (tag === 'path') {
      ctx.stroke(new Path2D(a.d))
    }
  }
  ctx.stroke()
  ctx.restore()
}
