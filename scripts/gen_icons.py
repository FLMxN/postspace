import json, re, pathlib
NAMES = ["landmark","store","crown","bird","hourglass","dna","house","telescope","handshake","swords"]
root = pathlib.Path("node_modules/lucide-react/dist/esm/icons")
out = {}
for name in NAMES:
    text = (root / (name + '.js')).read_text(encoding='utf-8')
    m = re.search(r'createLucideIcon\("[A-Za-z]+", \[(.*?)\n\]\);', text, re.S)
    body = '[' + m.group(1) + '\n]'
    body = re.sub(r'([{,\s])([A-Za-z0-9-]+):', r'\1"\2":', body)
    out[name] = json.loads(body)
rows = ['export const iconNodes = {']
for name in NAMES:
    dump = json.dumps(out[name], ensure_ascii=False, separators=(',', ':'))
    rows.append('  %s: %s,' % (name, dump))
rows.append('}')
rows.append('')
pathlib.Path('src/icons.js').write_text('\n'.join(rows), encoding='utf-8')
print('icons', len(NAMES))
