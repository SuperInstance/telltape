# Prior work, and what it says against us

Short notes on research that bears on this tool. "Preprint" means no
peer-reviewed venue was shown where it was found. These are pointers to
read, not results reproduced here.

## The gate is a fixed pixel threshold

`gate_diff` (default 3.0, mean absolute pixel difference) decides which
tiles are embedded at all. What it skips, the cascade never sees.

[Reducto](https://www.cs.princeton.edu/~ravian/publications/reducto_sigcomm20.pdf)
(Li et al., SIGCOMM 2020) studied exactly this kind of filter for video
analytics: a fixed frame-difference threshold rarely met its accuracy
target, and the best threshold moved with the content. [GRID.md](GRID.md)
already records that the gate is a ranker, not a separator. Treat it as a
known limit.

## What has and has not been measured

The cases here where hits and misses are scored are staged, or assembled
from still photos ([EXAMPLES.md](EXAMPLES.md)). They do not say how often
the gate or the cascade misses something, or fires falsely, on a camera
left running.

## Distance from a tile's own history is our idea

The score is how far a tile's embedding has moved from that tile's own
past. That is telltape's mechanism. It is not I-JEPA "prediction error":
[I-JEPA](https://arxiv.org/abs/2301.08243) (Assran et al., ICCV 2023) is
an image model that predicts the representations of masked blocks from
their context, and has no notion of time. Here it serves only as an image
embedder.

## Ideas to try (none built)

- **A threshold that adapts per stream**, judged by what it misses against
  embedding everything, on real footage (after Reducto).
- **Dense video features** in place of per-tile image crops, through the
  [bring-your-own-embedder](BRING-YOUR-OWN-EMBEDDER.md) seam:
  [V-JEPA 2.1](https://arxiv.org/abs/2603.14482) (Mur-Labadia et al., 2026,
  preprint). The thresholds would need calibrating again, and the model's
  licence has not been checked.
- **A variability value beside the score**, so a tile that is always busy
  and a tile that surprised us read differently. In people, prediction
  error and prediction uncertainty each help mark where events begin
  ([Nguyen et al., eLife 2025](https://elifesciences.org/articles/107955)).
