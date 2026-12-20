# Probability, Random Variables, and Stochastic Processes

Independent study notes for Athanasios Papoulis and S. Unnikrishna Pillai, McGraw-Hill fourth edition (©2002, U.S. ISBN 9780073660110). Explanations, examples, diagrams and study checks are original. The guide covers both parts, all sixteen chapters, and the eight chapter appendices.

- [Chapter index](CHAPTERS.md)
- [Python and Rust lab](examples.md)
- [Edition and sources](REFERENCES.md)

Run `python3 -m http.server 8000` from the checkout and open `http://localhost:8000/` for the searchable reader. It loads public rendering libraries; the Markdown also works on its own. GitHub Pages is not enabled.

## Edition scope

The 1965 first edition's complete section sequence could not be verified. This clearly labeled fourth-edition companion does not claim first-edition correspondence.

## First-passage lab

First arrivals and terminal positions answer different questions. A fair one-dimensional walk can hit +2 and finish back at zero. The example tracks the probability of the first visit by a finite deadline, then checks exact dynamic counts by enumerating entire paths.

![First arrivals at a boundary on a short random walk](diagrams/walk.svg)
