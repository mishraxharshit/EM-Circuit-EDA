# Vision

## The problem
Analog and RF circuits are still designed largely by hand and by trial and error. The tools
that predict a layout's electromagnetic (EM) behaviour, the tools that simulate the circuit
and the tools that score the result do not share gradients. A designer cannot ask "which way
should I move this wire to improve the gain?" and get an exact, fast answer.

## The research bet
If the whole chain is differentiable and every link is verified against a trusted reference,
then optimisation and machine learning can be used on real layouts, with answers that can be
checked rather than trusted.

```
layout -> EM / parasitics -> circuit model -> circuit simulation -> performance metric
```

## Principles
1. **Everything is tested.** A claim is "works" only when a test proves it. See the status
   table in the README.
2. **Owner writes the research core.** The assistant writes scaffolding and tests; the owner
   derives and implements the solvers. This is how the owner learns the field and also what
   makes the work defensible as original.
3. **Gated complexity.** New areas (3D EM, devices, ML, company) start only when the gate of
   the previous area is passed. Breadth without depth does not produce a paper.
4. **Open by default.** Code is Apache-2.0, decisions and failures are in the journal.
5. **Honest status.** Unverified things are labelled unverified.

## Four tracks
| Track | Question | Output |
|---|---|---|
| Science | Are the gradients through EM + circuit correct and useful? | A paper |
| Engineering | Can it run fast on real hardware (GPU)? | The open-source stack |
| Learning | Can the owner derive and rebuild every part? | Theory notes and own code |
| Venture | Is there a product or service around it? | Decision after the first paper |

The tracks and their gates: [research paper plan](../02-research/publication-plan.md),
[curriculum](../03-planning/learning-curriculum.md), [company path](../07-venture/company-path.md),
[open problems](../02-research/research-ladder.md).
