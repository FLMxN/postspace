# Postspace

Postspace is a browser-only political profile quiz with 80 questions, five axes, ideological matches, and nearby public figures. Answers and calculations stay in the browser; the site does not need a server or API.

## Run locally

```sh
npm ci
npm run dev
```

Create the static production site in `dist/` with:

```sh
npm run build
```

The contents of `dist/` are static HTML, CSS, JavaScript, and assets, ready for GitHub Pages or another static host.

## Publish on GitHub Pages

In **Settings → Pages → Build and deployment**, choose **GitHub Actions** as the source. The included workflow builds and publishes `dist/` after each push to `main` or `master`; you can also start it from the **Actions** tab.

Relative asset paths support both a custom domain and the usual `https://<user>.github.io/<repository>/` address.

## How the quiz scores

Each of the 80 items belongs to exactly one axis (16 per axis) and is worded so
that either pole can be endorsed. Answers are a five-point scale:

| key | meaning | weight |
|-----|---------|--------|
| `1` | yes | +1 |
| `2` | lean yes | +0.5 |
| `3` | neutral | 0 |
| `4` | lean no | −0.5 |
| `5` | no | −1 |
| `s` | skip | not counted |

`y` / `n` / `x` still work as shorthand for `1` / `5` / `3`. A coordinate is the
mean weight of the answers on its axis, so skipping shrinks the sample instead of
biasing it; axes with fewer than four answers are flagged as low confidence.

The five axes are market ↔ planning, autonomy ↔ regime, progress and
enhancement ↔ tradition and nature, minimalism ↔ maximalism, universalism ↔
particularism. Axis values run from −1 to +1, so a profile is a point in a
5-dimensional cube.

Ideological labels come from a table in `src/ideas.rs`: an idea matches when the
vector clears every threshold of its box. Matches are ranked by how far inside
the box the vector sits, minus a small penalty on the box volume so a tight
label beats a roomy one; one label per family, five labels at most. When no box
contains the profile - the usual case for a half-hearted quiz result - the CLI
and the web app fall back to the three nearest boxes and mark them as such.
Figure similarity is the normalised distance between your point and the hand-assigned
vector of each of the 60 reference figures in `src/vectors.rs`.

## Rust CLI

The separate Rust CLI can still be run with `cargo run`. It is not needed to build or host the website.

```sh
cargo run -- --vector -0.95 0.85 0.65 0.15 -0.9   # score a vector directly
cargo test --release                                      # bank, ideas, figures, card
python3 scripts/gen_questions.py                          # questions.json from assessment.rs
python3 scripts/convert_ideas.py                          # rust-data.js from ideas.rs + vectors.rs
python3 scripts/gen_figures.py                            # vectors.rs from the authored table
python3 scripts/gen_ideas.py                             # label boxes from the figure roster
```
