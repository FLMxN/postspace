#!/usr/bin/env python3
import pathlib, re, sys
ROOT = pathlib.Path(__file__).resolve().parent.parent
PAD = 0.10
SPREAD = 0.40
I = [
 ('verticalist (siloviki state)', 'вертикалист (силовое государство)', 'Russian power', ['Vladimir Putin', 'Dmitry Medvedev']),
 ('sovereign postmodernist', 'суверенный постмодернист', 'Russian power', ['Vladislav Surkov']),
 ('nuclear realist', 'ядерный реалист', 'Russian power', ['Sergey Karaganov']),
 ('state TV propagandist', 'государственный пропагандист', 'Russian power', ['Vladimir Solovyov']),
 ('Russian imperialist', 'русский имперец', 'Russian imperial right', ['Alexander Prokhanov']),
 ('Orthodox imperialist', 'православный империалист', 'Russian imperial right', ['Konstantin Malofeev', 'Nikita Mikhalkov']),
 ('irredentist militant', 'ирредентист-милитарист', 'Russian imperial right', ['Igor Strelkov']),
 ('national-bolshevik (Nazbol)', 'национал-большевик (нацбол)', 'Russian imperial right', ['Eduard Limonov', 'Zakhar Prilepin']),
 ('Eurasianist / Duginist', 'евразиец / дугинист', 'Russian imperial right', ['Alexander Dugin']),
 ('street ultra / vigilante', 'уличный ультрас', 'Russian street ultra', ['Maxim Martsinkevich (Tesak)', 'Egor Prosvirnin']),
 ('technocrat-manager', 'технократ-менеджер', 'Russian technocracy', ['German Gref']),
 ('fiscal liberal', 'фискальный либерал', 'Russian technocracy', ['Alexei Kudrin']),
 ('warlord oligarch', 'военный олигарх', 'Russian technocracy', ['Yevgeny Prigozhin']),
 ('anti-war entrepreneur', 'антивоенный предприниматель', 'Russian business / IT', ['Oleg Tinkov']),
 ('tech emigrant', 'техно-эмигрант', 'Russian business / IT', ['Pavel Durov', 'Arkady Volozh']),
 ('opposition oligarch', 'олигарх-оппозиционер', 'Russian business / IT', ['Mikhail Khodorkovsky']),
 ('anti-corruption liberal', 'антикоррупционный либерал', 'Russian liberal opposition', ['Alexei Navalny', 'Garry Kasparov']),
 ('urbanist blogger', 'урбанист-блогер', 'Russian liberal opposition', ['Maxim Kats', 'Ilya Varlamov']),
 ('libertarian socialist', 'либертарный социалист', 'Russian left', ['Mikhail Svetov']),
 ('Soviet left patriot', 'советский левый патриот', 'Russian left', ['Nikolay Platoshkin', 'Dmitry Puchkov (Goblin)']),
 ('Kremlin conspiracy theorist', 'кремлёвский конспиролог', 'Russian conspiracy / cosmism', ['Mikhail Khazin']),
 ('Russian cosmist', 'русский космист', 'Russian conspiracy / cosmism', ['Dmitry Itskov']),
 ('neoreactionary (NRx)', 'неореакционер (NRx)', 'Post-liberal right', ['Curtis Yarvin (Mencius Moldbug)']),
 ('Landian accelerationist', 'лэндианский акселерационист', 'Post-liberal right', ['Nick Land']),
 ('Bronze Age mindset (BAPist)', 'мышление Бронзового века (BAPist)', 'Post-liberal right', ['Bronze Age Pervert (Costin Alamariu)']),
 ('MAGA populist', 'MAGA-популист', 'Post-liberal right', ['Donald Trump', 'JD Vance']),
 ('alt-right identitarian', 'альтрайт-идентитарист', 'Post-liberal right', ['Nick Fuentes']),
 ('manosphere strongman', 'маносферный силовик', 'Post-liberal right', ['Andrew Tate']),
 ('traditionalist self-help guru', 'традиционалист-коуч', 'Post-liberal right', ['Jordan Peterson']),
 ('techno-monarchist', 'техномонархист', 'Tech elite', ['Elon Musk']),
 ('venture accelerationist', 'венчурный акселерационист', 'Tech elite', ['Peter Thiel']),
 ('techno-optimist (e/acc)', 'технооптимист (e/acc)', 'Tech elite', ['Sam Altman']),
 ('crypto-libertarian', 'криптолибертарианец', 'Tech elite', ['Vitalik Buterin', 'Balaji Srinivasan']),
 ('defense-tech nationalist', 'оборонный технонационалист', 'Tech elite', ['Palmer Luckey']),
('technological republican', 'технологический республиканец', 'Tech elite', ['Alex Karp']),
 ('singularitarian', 'сингулярианец', 'Rationalists / governance', ['Eliezer Yudkowsky']),
 ('technocratic globalist', 'технократ-глобалист', 'Rationalists / governance', ['Ursula von der Leyen', 'Yuval Noah Harari']),
 ('critical theorist', 'критический теоретик', 'Western left', ['Slavoj Žižek', 'Michel Foucault']),
 ('universalist left', 'универсалистские левые', 'Western left', ['Noam Chomsky']),
 ('climate activist', 'климатический активист', 'Western left', ['Greta Thunberg']),
 ('party-state modernizer', 'партийный государственник-модернизатор', 'Non-Western powers', ['Xi Jinping']),
 ('Hindu-nationalist modernizer', 'хиндутва-модернизатор', 'Non-Western powers', ['Narendra Modi']),
('soviet-nostalgic autocrat', 'советско-ностальгический автократ', 'Non-Western powers', ['Alexander Lukashenko']),
 ('Marxist-Leninist (vanguardist)', 'марксист-ленинец (авангардист)', '20th-century canon', ['Vladimir Lenin']),
 ('Maoist', 'маоист', '20th-century canon', ['Mao Zedong']),
 ('anarcho-communist', 'анархо-коммунист', '20th-century canon', ['Nestor Makhno']),
 ('Evolian traditionalist', 'эволианский традиционалист', '20th-century canon', ['Julius Evola']),
 ('classical liberal', 'классический либерал', '20th-century canon', ['Friedrich Hayek']),
 ('state conservative émigré', 'государственник-эмигрант', '20th-century canon', ['Ivan Ilyin']),
 ('anti-totalitarian conservative', 'антитоталитарный консерватор', '20th-century canon', ['Aleksandr Solzhenitsyn']),
 ('authoritarian realist', 'авторитарный реалист', '20th-century canon', ['Carl Schmitt']),
('fascist corporatist', 'фашист-корпоративист', '20th-century canon', ['Benito Mussolini']),
 ('national socialist', 'национал-социалист', '20th-century canon', ['Adolf Hitler']),
 ('guerrilla revolutionary', 'партизанский революционер', '20th-century canon', ['Che Guevara']),
('wartime national liberal', 'военный национальный либерал', 'Contemporary world', ['Volodymyr Zelenskyy']),
 ('anarcho-capitalist', 'анархо-капиталист', 'Contemporary world', ['Javier Milei']),
 ('religious universalist', 'религиозный универсалист', 'Contemporary world', ['Pope Francis']),
]

PROFILE = re.compile(r'profile\(\s*"([^"]+)",\s*"([^"]+)",\s*(.*?)\)', re.S)
NUM = re.compile(r'-?\d+\.\d+')
COND = re.compile(r'\((\d), (true|false), Cmp::(\w+), (-?[\d.]+)\)')
UP = ('Lt', 'Le')

def figures(text):
    return {n: [float(x) for x in NUM.findall(b)] for n, _, b in PROFILE.findall(text)}

def box(points):
    out = []
    for axis in range(5):
        column = [p[axis] for p in points]
        lo, hi = min(column) - PAD, max(column) + PAD
        out.append((axis, False, "Ge", -1.0 if lo <= -1 else round(lo, 2)))
        out.append((axis, False, "Le" if hi >= 1 else "Lt", 1.0 if hi >= 1 else round(hi, 2)))
    return out

def fmt(conds):
    return ', '.join(f'({a}, {str(ab).lower()}, Cmp::{op}, {t:.2f})' for a, ab, op, t in conds)

def margin(conds, v):
    out = []
    for a, ab, op, t in conds:
        x = abs(v[a]) if ab else v[a]
        e = 1e-9 if op in ('Lt', 'Gt') else 0.0
        out.append(t - x - e if op in UP else x - t - e)
    return min(out)

def main():
    figs = figures((ROOT / 'src/vectors.rs').read_text(encoding='utf-8'))
    missing = [m for _, _, _, ms in I for m in ms if m not in figs]
    if missing:
        sys.exit('unknown figures: ' + ', '.join(missing))
    rows, all_boxes = [], []
    for name, name_ru, family, members in I:
        conds = box([figs[m] for m in members])
        all_boxes.append((name, conds))
        rows.append(f'Idea {{ name: "{name}", name_ru: "{name_ru}", family: "{family}", conds: &[{fmt(conds)}] }},')
    table = '\n'.join('    ' + r for r in rows)
    path = ROOT / 'src/ideas.rs'
    text = path.read_text(encoding='utf-8')
    head = text.index('pub const IDEAS: &[Idea] = &[') + len('pub const IDEAS: &[Idea] = &[')
    tail = text.index('\n];', head)
    if '--check' not in sys.argv:
        path.write_text(text[:head] + '\n' + table + text[tail:])
    for fname, vec in figs.items():
        hits = [n for n, c in all_boxes if margin(c, vec) >= 0]
        if len(hits) != 1:
            print(f'{len(hits):2d} {fname}: {", ".join(hits)}')
    zero = [n for n, c in all_boxes if margin(c, [0.0] * 5) >= 0]
    print('ideas', len(I), 'figures', len(figs), 'neutral hits', zero)

if __name__ == '__main__':
    main()
