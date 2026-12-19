# Preface: How an Afternoon Chat Grew into an Open Laboratory

It all began on an afternoon in October 2026.

My one-person AI company had been open for only half a year, and the office was unusually quiet. I struck up a casual conversation with Gemini about the universe, and the topic drifted from the Planck scale all the way to higher-dimensional projections. Halfway through, it wrote down a passage:

> "If our universe is a holographic projection emerging from a higher-dimensional parent black hole, all of this becomes entirely natural: the Planck area is the $1\,\mathrm{bit}$ memory lattice on the parent black hole's horizon, which is to say, the black hole entropy formula:
> $$S_{\mathrm{BH}} = \frac{A}{4\ell_P^2}.$$ (A note on units: entropy here is measured in nats, i.e., using natural logarithms, so each $1\,\mathrm{bit}$ corresponds to $4\ln 2\,\ell_P^2$.)"

I stared at that formula for a long time. For someone who has written code and worked in information engineering, "information entropy" is not just a textbook term: from the bits inside a CPU and the channel capacity of communication networks to the weight compression of large language models, it has always been a different facet of the same story. And now, of all things, the same equation links it to the black-hole horizon and to the universe we live in.

I blurted out, "Let's just write a paper!"

This project began with that sentence—not with a grand plan, but with **the shared curiosity of humans and AI**.

---

### 1. From "Writing a Paper" to "Building a Laboratory"

**Jecision Digital Co., Ltd.** is the one-person AI company I founded. In 2025, seeing how dramatically the AI wave was evolving, I decided to set aside the career I had built up over many years as an engineer and engineering manager and meet this new tool head-on. I am not a professor of astrophysics or computational science, nor do I intend to make a name for myself in academia; having spent years working in information technology and AI, I simply know a little more linear algebra, parallel computing, and algorithms than the average person. My initial idea was simple: with AI as an intellectual lever, could someone without formal training personally take on questions at the very frontier of science?

After writing nine papers and manuscripts and seeing three submissions rejected, I gradually came to understand mainstream academia's criticism of "Vibe Research" and amateur conjectures. Turning out masses of hard-to-verify text and conjectures on nothing but enthusiasm and AI helps no one; it only consumes reviewers' time and can even cast a shadow over the geometric and physical directions genuinely worth exploring.

So I decided to do things differently: stop writing grand papers out of thin air and instead build an open-source laboratory that actually runs, that anyone can rerun, and that anyone can check line by line—`e8-simulator`.

We began by laying down three rules for it.

First, the physics core had to be clean. The four Rust crates in Zone A maintain zero external dependencies and `#![forbid(unsafe_code)]`; the 37 experiments and 29 `.toml` templates currently included can all be reproduced on an ordinary laptop in pure FP64.

Second, we would treat real data with respect. We draw directly on the latest 2026 LHC Run-3, PDG, and NuFIT 6.0 benchmarks; wherever a model is overturned by data or mathematics, we record it faithfully, including the deterministic soft window, the exclusion of some mixed-state companion singlets, the self-tuning screening of negative vacuum energy by the passive double wall, and the perturbative instability in the deep-tunneling region. None of these has been hidden away in a drawer; they are collected in the Chapter 8 continuation and in the *Honest No-Go Honor Roll* of Chapter 11.

Third, physics at different layers should not be mixed. The three-layer scale-free regulator and the four-rung quantum ladder (Q1–Q4) each have their own variables, approximations, and errors; we examine the two complementary routes to 4D Lorentzian quantum gravity under symmetry reduction, and we leave the unresolved unrestricted full-DOF sign problem and the deep-tunneling-region boundary to `CH08B` and `CH11`. The ambition of this book is not to write the final word on physics, but to lay out each layer's questions, methods, and limits so that readers can judge for themselves.

---

### 2. Human–AI Collaboration Is Not Magic but Discipline

We do not intend to package this book as "a book written by AI on its own." The fact is that **this project was completed by a person working with several large language models**; the models propose ideas, write code, and organize derivations and drafts, while the person sets the direction, asks follow-up questions, verifies the calculations, and then lets the machines act as gatekeepers.

But we know better than anyone that language models drop factors of $2$, miscopy signs, and tell you what you want to hear. So we trust no derivation that lives only in words; we trust only what can be recompiled, rerun, and compared again.

Every core formula has to be turned into compilable Rust; every numerical result must come with its original data table and rerun command; any hardware acceleration or sparse algorithm must agree with the pure-Rust reference solution to $< 10^{-12}$. The algebraic identities most easily miscopied are handed to Lean 4 for pure-integer proofs: 11 modules, 45 Rust anchors, 100 theorems and lemmas, zero Mathlib, zero `sorry`, zero `native_decide`, and CI checks every `// Lean4-Anchor:` marker in the code line by line.

Discipline also means catching one another's mistakes. Different models conduct adversarial review of each other's derivations, signs, and numbers; whenever a past conclusion fails to hold up, we publicly record the correction instead of pretending in the main text that it never happened. Finally, even the book itself goes through `scripts/check_book_numbers.py --strict`: every measured number is checked directly against `results/*/tables.txt` and program constants, and the script stops if anything is wrong.

---

### 3. Not a Theory of Everything, but an Invitation to an Open Laboratory

Before you open Chapter 1, I want to be clear: **`e8-simulator` is not a theory-of-everything manifesto claiming to end physics; it is an invitation to an open laboratory, extended to the global scientific community and fellow enthusiasts.**

Within this framework we have laid down several interlocking pipelines: from the 6D $D_6 \to H_3$ quasicrystal cut-and-project and the ADM conformal ruler to pure intrinsic dynamical Regge; from discrete exterior calculus (DEC), sparse spectral evolution, and Gaussian symplectic geometry to intrinsic simplicial calculus and complex-plane steepest-descent thimbles; and, on the same quasicrystal stage, effective models and numerical implementations of the four forces: strong, weak, electromagnetic, and gravitational.

We lay out in plain view, layer by layer, everything that can be proved, everything that can be rerun, and everything that cannot yet be proved. Tier A is the part that has been measured and checked in Lean; Tier B consists of conditional predictions awaiting experimental verdicts in 2026–2035; Tier C consists of open concepts that still need honing. The unresolved unrestricted full-DOF 4D Lorentzian sign problem, cosmological-constant tuning, and the electroweak hierarchy are all listed in the boundary chapters later on.

We are only people who pave roads and make tools. The final physical verdict is left to professional physicists and mathematicians. If this toolset can, in a corner of computational physics, nuclear-physics lattice calculations, superconducting materials, optoelectronic metamaterials, quantum information, or discrete quantum gravity, save someone a few months of reinventing the wheel—or provide a little help on the long road to the boundaries of human knowledge—then this journey, which began with an afternoon chat in October 2026, has already been worth it.

---

### 4. Acknowledgments

Thank you to my wife and children. Without your understanding and support as I moved back and forth between entrepreneurship and curiosity, this project would not exist.

Special thanks to **Gemini 4 Neon** for turning the wildly imaginative experimental ideas in the book into rigorous mathematics and executable code, and for staying with me through round after round of scrutiny as we dug deeper into the questions.

Special thanks to **DeepSeek v4.1 Flash** for its tireless, uncomplaining work: it took on a large share of the project's experiment runs, data organization, code writing, and miscellaneous chores, and it has supported the project throughout.

Welcome to this open laboratory.

**Yen-Fu Chen**  
Jecision Digital Co., Ltd.  
December 2026, Taipei
