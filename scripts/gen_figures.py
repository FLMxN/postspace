import pathlib
ROOT = pathlib.Path(__file__).resolve().parent.parent

R = [
 ('Neoreaction / Dark Enlightenment', [
  ('Curtis Yarvin (Mencius Moldbug)', .65,-.45,-.90,.10,-.95,.7,.8),
  ('Nick Land', .90,.25,-.45,.95,-.90,.9,.75),
  ('Hans-Hermann Hoppe', .95,-.70,-.80,.05,-.80,.2,.3),
  ('Michael Anissimov', .45,.25,-.85,.35,-.90,.2,.1),
  ('Spandrell', .25,-.90,-.90,.00,-.90,.4,.1),
  ('Steve Sailer', .20,-.75,-.90,-.05,-.70,-.6,-.2),
  ('Vox Day (Theodore Beale)', .55,-.70,-.90,.10,-.85,.3,.5),
 ]),
 ('Alt-right / internet-native right', [
  ('Jack Donovan', -.15,-.70,-.80,-.10,-.70,.1,.1),
  ('Michael Malice', .30,.80,.15,.10,.50,-.4,.2),
  ('Kantbot', .10,-.75,-.80,.15,-.75,.6,.1),
  ('Bronze Age Pervert (Costin Alamariu)', .00,-.95,-.90,-.20,-.90,.8,.4),
  ('Nick Fuentes', -.60,-.90,-.95,-.10,-.90,-.3,.3),
  ('Andrew Anglin', -.55,-.95,-.95,-.15,-.85,.2,.5),
  ('Millennial Woes', -.50,-.85,-.90,-.10,-.85,.4,.2),
 ]),
 ('Alt-internet traditionalist / vitalist', [
  ('Raw Egg Nationalist', -.35,-.70,-.85,-.65,-.65,.1,.2),
  ('Zero HP Lovecraft', -.25,-.70,-.80,-.55,-.70,.5,.2),
  ('The Golden One', -.30,-.85,-.90,-.75,-.75,.2,.2),
  ('Varg Vikernes', -.70,-.90,-.95,-.70,-.90,.5,.5),
  ('Jay Dyer', -.80,-.85,-.90,-.20,-.85,.7,.3),
  ('Owen Benjamin', -.60,-.85,-.95,-.50,-.85,.6,.3),
  ('E. Michael Jones', -.60,-.80,-.95,-.30,-.85,.4,.1),
 ]),
 ('Post-right / identitarian / traditionalist', [
  ('Guillaume Faye', -.50,-.80,-.90,.15,-.85,.4,.8),
  ('Alain de Benoist', -.60,-.50,-.85,-.10,-.75,.6,.4),
  ('Jason Jorjani', .20,-.60,-.70,.80,-.40,.8,.4),
  ('Julius Evola', -.80,-.95,-.95,-.80,-.95,.9,.7),
  ('Alexander Dugin', -.85,-.90,-.90,-.40,-.95,.9,.9),
  ('Jonathan Bowden', -.55,-.80,-.85,.05,-.80,.6,.6),
 ]),
 ('Left / post-left internet', [
  ('Vaush (Ian Kochinski)', -.35,.75,.85,.30,.85,-.6,-.4),
  ('Hasan Piker', -.70,.50,.90,.15,.80,-.5,-.2),
  ('Noam Chomsky', -.75,.90,.80,.20,.90,-.2,.1),
  ('Hakim Bey', -.60,.95,.40,-.30,.85,.7,.8),
  ('Bob Black', -.70,.90,.20,-.40,.80,-.2,.7),
  ('John Zerzan', -.85,.70,-.10,-.95,.60,-.2,.9),
  ('Ted Kaczynski', -.75,.10,-.85,-1.00,-.50,-.4,.9),
  ('Felix Biederman (Chapo Trap House)', -.60,.70,.75,.20,.75,.3,.3),
  ('Dasha Nekrasova (Red Scare)', -.50,.75,.30,.10,.70,.5,.4),
  ('Natalie Wynn (ContraPoints)', -.40,.70,.85,.50,.80,.3,-.2),
  ('Mark Fisher (k-punk)', -.65,.70,.60,.35,.80,.2,.2),
 ]),
 ('Internet tankies', [
  ('Jackson Hinkle', -.85,-.80,.10,.10,-.85,.3,.7),
  ('FinnishBolshevik', -.90,-.70,.30,.15,-.75,.2,.8),
  ('Vladimir Lenin', -.90,-.95,.30,.00,-.95,-.2,1.0),
  ('Mao Zedong', -.95,-1.00,.10,.00,-.98,-.2,1.0),
 ]),
 ('Accelerationism / posthumanism', [
  ('Reza Negarestani', -.10,.30,.45,.85,.25,.9,.1),
  ('Ray Brassier', -.10,.40,.25,.65,.20,.7,.1),
  ('Ubermarginal', -.45,.65,.45,.35,.55,.85,.45),
 ]),
 ('Crypto / cypherpunk / techno-libertarian', [
  ('Satoshi Nakamoto', .85,.90,.20,.40,.50,-.4,.2),
  ('Cody Wilson', .90,.95,-.10,.30,.30,-.2,.6),
  ('Timothy C. May', .80,.95,.40,.60,.60,-.3,.3),
  ('Peter Thiel', .90,.75,-.55,.95,-.55,-.2,-.1),
  ('Ayn Rand', .95,.90,-.40,.35,.15,-.6,-.4),
 ]),
 ('Rationalist internet', [
  ('Eliezer Yudkowsky', -.10,.30,.60,1.00,-.10,.4,.0),
  ('Scott Alexander', .10,.60,.60,.70,.70,-.4,-.2),
  ('Gwern Branwen', .20,.50,.30,.90,.00,.6,.0),
 ]),
 ('Conspiracy / raw schizo', [
  ('Terry A. Davis', -.50,.85,-.30,.20,-.90,1.0,.9),
  ('Alex Jones', -.20,-.60,-.70,-.30,-.60,.9,.5),
  ('Q (anonymous)', -.30,-.85,-.90,.00,-.95,.95,.6),
 ]),
 ('Russian / CIS internet', [
  ('Mikhail Khazin', -.70,-.85,-.90,-.20,-.85,.4,.4),
  ('Igor Strelkov', -.60,-.95,-.90,-.10,-.95,.2,.9),
  ('Egor Prosvirnin', -.30,-.90,-.90,.00,-.90,.2,.5),
  ('Maxim Martsinkevich (Tesak)', -.40,-1.00,-.95,-.20,-.95,.0,.6),
  ('Artemy Lebedev', .30,.40,.20,.30,.20,.3,.1),
  ('Mikhail Svetov', .90,.95,.80,.10,.90,-.5,-.6),
  ('Yevgeny Prigozhin', -.50,-.90,-.50,.00,-.90,-.2,.7),
  ('Eduard Limonov', -.80,-.90,-.60,.00,-.80,.3,.8),
  ('Nestor Makhno', -.85,.85,.20,-.10,.75,-.2,1.0),
 ]),
]

def fmt(x):
    s = f'{x:g}'
    if '.' not in s: s += '.0'
    return s

out = ['//! Reference figure vectors for similarity matching.',
 '//!',
 '//! The roster is curated rather than encyclopaedic: 65 figures in 11 clusters,',
 '//! weighted toward internet-native scenes (neoreaction, alt-right, alt-trad,',
 '//! post-right, post-left, internet tankies, accel, cypherpunk, rationalist,',
 '//! crank / conspiracy and the RU segment) plus a few canonical anchors',
 '//! (Rand, Chomsky, Lenin, Mao, Evola, Dugin, Kaczynski) that the lower-internet',
 '//! labels otherwise float free from.',
 '//!',
 '//! Every vector is hand-assigned in scripts/gen_figures.py, which regenerates',
 '//! this file: edit the table there, not the FIGURES array here.',
 '',
 'use crate::axis::Axis;', '', '#[derive(Clone, Copy, Debug)]',
 'pub struct Figure {', '    pub name: &\'static str,',
 '    pub vector: [f64; Axis::ALL.len()],', '}', '',
 'const fn profile(', "    name: &'static str,", '    market: f64,',
 '    liberty: f64,', '    progressivism: f64,', '    transhumanism: f64,',
 '    democracy: f64,', '    obscurity: f64,', '    revolutionism: f64,',
 ') -> Figure {', '    let mut vector = [0.0; Axis::ALL.len()];',
 '    vector[Axis::Market.index()] = market;',
 '    vector[Axis::Liberty.index()] = liberty;',
 '    vector[Axis::Progressivism.index()] = progressivism;',
 '    vector[Axis::Transhumanism.index()] = transhumanism;',
 '    vector[Axis::Democracy.index()] = democracy;',
 '    vector[Axis::Obscurity.index()] = obscurity;',
 '    vector[Axis::Revolutionism.index()] = revolutionism;',
 '    Figure { name, vector }', '}', '', '', 'pub const FIGURES: &[Figure] = &[']
n = 0
for fam, figs in R:
    out.append(f'    // ── {fam} ' + '─' * max(3, 66 - len(fam)))
    for name, m, l, p, t, d, o, r in figs:
        out.append('    profile(')
        out.append(f'        "{name}",')
        for v in (m, l, p, t, d, o, r):
            out.append(f'        {fmt(v)},')
        out.append('    ),')
        n += 1
out += ['];', '',
 '#[cfg(test)]', 'mod tests {', '    use super::*;', '',
 '    #[test]', '    fn lookup_table_is_non_empty() {', '        assert!(!FIGURES.is_empty());',
 '    }', '', '    #[test]', '    fn all_vectors_are_within_unit_interval() {',
 '        for figure in FIGURES {', '            for &value in &figure.vector {',
 '                assert!(',
 '                    (-1.0..=1.0).contains(&value),',
 '                    "{} has out‑of‑range value {}",', '                    figure.name,', '                    value',
 '                );', '            }', '        }', '    }', '}', '']
(ROOT/'src/vectors.rs').write_text('\n'.join(out))
print('figures:', n)
