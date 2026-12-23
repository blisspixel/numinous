# Mathematics: room truth and numerical evidence

**Status (reviewed 2026-12-21).** Built and Measured: reviewed room equations
and numerical regressions below, whole-frame and regional CPU plus GPU
post-stack photosensitivity sweeps, and twenty-four executable core mathematical
oracles (`crates/core/src/oracles.rs`, CLI `numinous oracles`). Open:
independent mathematical review of the full catalog.

This document owns the mathematical review of implemented rooms. Room design
lives in `ROOMS.md`, general testing in `QUALITY.md`, and priorities in
`ROADMAP.md`. A deterministic render establishes reproducibility, not the truth
of the depicted model. Catalog presence is not mathematical certification.

## What a room must make defensible

- State the governing object, equations, units or nondimensionalization, and
  admitted parameter range. Distinguish a physical model from a metaphor.
- Keep controls, initial conditions, readouts, sound mappings, and pictures
  attached to the same declared experiment. A control must not silently change
  an unrelated parameter.
- Check an independent mathematical consequence: conservation, symmetry,
  normalization, an analytic limit, an exact small case, or a known counterexample.
  A renderer compared only with itself cannot establish those consequences.
- For numerical evolution, declare the method, time step, horizon, error
  measure, and sampled domain. Check refinement. Long chaotic trajectories need
  not agree point by point when precision changes.
- Check geometry as well as equations. Axes, focus positions, aspect correction,
  sampled time, and the distinction between an arc and its chord can change the
  lesson even when an equation solver has a tiny residual.
- Keep theorem, conjecture, approximation, and empirical observation distinct
  in the reveal. Finite sampling cannot prove an infinite claim.

## September 2026 review

Scope: the Kepler Areas, Lotka-Volterra, Lorenz, Spherical Harmonics,
Lissajous, Standing Wave, Simple Pendulum, and Braess implementations, plus the
shared numerical step used by Double Pendulum and the claims in Wet Oracle.
The alpha 18 corrections add Henon-Heiles, Van der Pol, Duffing, and
Gray-Scott. This is a focused source and
numerical review, not an independent sign-off of the catalog (355 rooms at that
review; now 365).

### Kepler Areas

For a centered ellipse, `x = a cos(E)`, `y = b sin(E)`, and
`M = E - e sin(E)` put perihelion at positive x and the sun at `+a e`.
The previous renderer put the sun at `-a e`. At `e = 0.2`, the new geometric
area test exposed a sector error of about 36 percent despite a passing solver
residual test. The focus now agrees with the timing; equal-time sectors use
orbital arcs. Surface aspect correction preserves a circle on pixels and text
cells. The speed wager treats only `e = 0` as circular, so a slightly elliptical
orbit no longer earns an incorrect SAME answer.
Small positive eccentricities retain a visible positive speed difference in
the graded text, even when floating-point addition or display rounding would
otherwise print a unit ratio.

The tests triangulate pre-rounding renderer positions about the actual sun and
compare six sectors with `pi*a*b/6` at `e = 0, 0.2, 0.6, 0.9`, with relative
quadrature error below `1e-5`. A separate finite-time displacement ratio checks
faster motion at the nearer apsis against `(1+e)/(1-e)`. Pixel rounding and
polygonal arc drawing remain visual approximations.

Source: [MIT 16.346, Lecture 3, Kepler's equation](https://ocw.mit.edu/courses/16-346-astrodynamics-fall-2008/379eae1a78cf9ad58247058dffbae3ac_lec_03.pdf),
especially the centered ellipse, focal distance, and area derivation.
Implementation and regressions: `crates/core/src/rooms/kepler_laws.rs` and
`kepler_aha.rs`.

### Lotka-Volterra

The room uses `x' = x(alpha - beta*y)` and
`y' = y(delta*x - gamma)`, with `beta = 0.5`, `delta = 0.4`,
`0.4 <= alpha <= 2.2`, and seeded `gamma` in `0.30, 0.32, 0.34, 0.36`.
Positive nonequilibrium solutions lie on closed levels of
`H = delta*x - gamma*ln(x) + beta*y - alpha*ln(y)`.

Forward Euler plus a population floor fabricated outward spirals. The first
sampled regression found an absolute H drift of about `0.0122`. RK4 in
`u = ln(x), v = ln(y)` now evolves positivity in the coordinates, with
`u' = alpha - beta*exp(v)` and `v' = delta*exp(u) - gamma`.
At step `0.01` over 48 time units, 144 sampled paths have maximum absolute
H drift about `1.25e-7`, below the `1e-6` test budget. This is a bounded
approximation, not exact conservation or a guarantee for arbitrary parameters.

All six paths now share one pair of axes. Repeating a hand action no longer
changes the predator death rate, and the equilibrium readout uses the same
`(gamma/delta, alpha/beta)` as the model. Tests also check stationarity,
positivity, and short-time fourth-order refinement.

Source: [Scholarpedia, Predator-prey model](https://www.scholarpedia.org/article/Predator-prey_model),
the model's conserved quantity and positive closed level curves.
Implementation and regressions: `crates/core/src/rooms/lotka_volterra.rs`.

### Lorenz and the shared integration method

Lorenz uses `x' = sigma*(y-x)`, `y' = x*(rho-z)-y`,
`z' = x*y-beta*z`, with `sigma = 10`, `beta = 8/3` and step `0.005`.
The background sweeps `rho` from 24 to 30; the named twin experiment uses
`rho = 28` over at most 45 time units. Replacing Euler with RK4 resolves the
analytic invariant-axis test: when `x = y = 0`, `z(t) = z(0)*exp(-beta*t)`.
The old step missed that one-second check by about `0.0247` from `z(0)=20`.
The test budget is now `1e-8`.

Other checks cover all three equilibria, half-turn symmetry, one-second step
refinement at `rho = 24, 28, 30`, the default `rho = 28, seed = 0` path bounded
after its four-unit transient, and the exact initial
twin perturbation. These checks do not certify the full chaotic trajectory or
estimate a Lyapunov exponent. The reveal distinguishes determinism from
long-range predictability and an attractor from a finite smooth path.
The status distinguishes the fixed twin parameter from the phase-selected
field parameter used by the background and clicked shadows. The picture uses
a fixed `x = [-25,25], z = [0,55]` window; legitimate clicked transients can
leave that window while integration continues. This is a disclosed display
limit, not evidence of numerical instability or a full-domain bounding proof.

The shared RK4 step also serves Lotka-Volterra, Double Pendulum, and the
alpha 18 Henon-Heiles, Van der Pol, Duffing, and Gray-Scott corrections.
Independent exponential growth/decay tests
check fourth-order convergence; a harmonic
oscillator checks return and energy error. Double Pendulum retains its own
energy, reach, release, and refinement tests and its existing time step.

Sources: [Lorenz equations and their symmetry](https://www.scholarpedia.org/article/Equivariant_dynamical_systems),
[Sprott's Lorenz Lyapunov calculations](https://sprott.physics.wisc.edu/chaos/lorenzle.htm).
Implementation: `crates/core/src/numerics.rs` and the corresponding room files.

### Spherical Harmonics

The room exposes the 16 real spherical harmonics with `0 <= l <= 3` and
`-l <= m <= l`. The coefficient for `l = 3, |m| = 2` carried an extra factor
of one half, so those two modes had squared sphere integral `0.25` instead of
`1`. Removing it restores their normalization. Unsupported private modes now
return no value instead of fabricating an unrelated function.

The regressions check all 256 pairwise inner products and the independent
pointwise addition theorem. The reveal distinguishes the drawn angular
amplitude from a full hydrogen orbital and its probability density. No radial
wavefunction or full atomic simulation is claimed.

Sources: [NIST DLMF, spherical-harmonic definition](https://dlmf.nist.gov/14.30.E1),
[addition theorem](https://dlmf.nist.gov/14.30.E9), and
[hydrogen separation](https://dlmf.nist.gov/18.39.E24).
Implementation and regressions: `crates/core/src/rooms/harmonics.rs`.

### Lissajous

The room uses unit-amplitude oscillators
`x(theta) = cos(fx*theta + phase_x)` and
`y(theta) = sin(fy*theta + phase_y)`. With no hand, `fx = 3` and
`fy = 2 + 3*t` for a bounded gallery phase `0 <= t <= 1`. A hand chooses
integer frequencies from 1 through 8 in eight equal-width intervals; the
gallery then changes relative phase
without changing that tuning. The oscillator parameter and gallery phase are
distinct. All displayed hand ratios are rational.

The previous seeded x perturbation added another sinusoid of the same frequency
and clamped the sum, flattening peaks for seeds with amplitude above one.
Seed variation now changes phase, and one spatial scale preserves circles on
both pixels and text cells. A common margin keeps the full curve clear of the
App title and controls. A composed-frame regression checks every source curve
pixel at both supported sizes for a circle, a sweep, and the public 2:5 tuning;
the same test rejects the previous clipped framing.
Readout, rendered path, one-shot sound, and live
sound targets use the same accepted frequency pair. The sound is the ordered
pair `110*fx` and `110*fy` Hz; it does not reproduce the displayed phases.
The previous one-shot sound ignored the hand and rounded the continuous sweep:
at `t = 0.5`, a visible `3:3.5` ratio became an audible `3:4` ratio.

The live mixer now smooths both absolute frequencies, retaining each oscillator's
phase. Smoothing root and ratio independently used to create an unintended pitch
excursion when their changes should cancel: a fixed 880 Hz second voice could
pass 2 kHz. An independent phase-increment regression checks both directions,
frequency containment, and settling in `crates/audio/src/lib.rs`.

Independent checks use the sinusoidal recurrence, unit mean square, geometric
circle radius, and actual renderer axis crossings. They cover all 64 hand
tunings at four seeds and sampled continuous phases. A separate counterexample
uses `fx = 3, fy = 3.5`: the position returns at `theta = 2*pi`, but y velocity
reverses, and the full motion's least positive period is `4*pi`. Endpoint
coincidence alone does not prove periodicity.

For positive frequencies a full period requires both oscillator phases to
advance by integer multiples of `2*pi`; such a period exists exactly when
their ratio is rational. Floating-point frequency values approximate an ideal
parameter model. Neither a finite trace nor an apparent gap can classify an
arbitrary expression as rational or irrational. Pleasantness of a musical
interval is also not a mathematical consequence of periodicity.

Source: [MIT 18.353, quasiperiodic functions and Lissajous figures, section 3](https://math.mit.edu/classes/18.353J/PSetAnswers/AnswerPSet_2024_07.pdf).
Implementation and regressions: `crates/core/src/rooms/lissajous.rs`.
[Returning home](experiments/returning-home.md) supplies four portable Studio
contrasts with exact formulas, including an ideal irrational ratio and a
period-1 starter to retune. The Studio closure trial uses the same condition
on a parametric pair, and on an overlay of two harmonic oscillators: a least
positive period exists exactly when the frequency ratio is rational, including
when both frequencies are rational multiples of one shared square root. The
reported period is that least value, which may be a fraction of the time unit
or a rational multiple of a reciprocal square root. Window cycle counts are
exact products. They are not peak counts, and a finite plot is not the proof.

### Standing Wave

For unit length and dimensionless speed `c = 2`, the room uses
`u(x,t) = A*sin(n*pi*x)*cos(2*pi*n*t + phase)`, with `1 <= n <= 8`.
It satisfies fixed endpoints and `u_tt = c^2*u_xx`; every mode shares the same
time coordinate and has period `1/n`. The previous renderer changed wavelength
but kept every mode's temporal frequency equal, silently changing wave speed.
Repeated selection also changed phase through the input-event count. Both
effects are removed. The reveal explicitly distinguishes the model's time from
wall-clock playback.

Central finite differences check the wave equation across all eight modes,
three phases, and two interior points, with residual budget
`1e-5*(1 + abs(u_tt))`. Separate tests check full and half periods and unchanged
rendering after repeated identical selection. These are model checks, not a
measurement of a physical instrument's tone or an audio-visual phase lock.
Source: [MIT 8.03, wave equation and normal-mode derivation](https://ocw.mit.edu/courses/8-03sc-physics-iii-vibrations-and-waves-fall-2016/e4278fad9bdd90bc05f163fd7f670f65_MIT8_03SCF16_Lec9.pdf).
Implementation and regressions: `crates/core/src/rooms/standing_wave.rs`.

### Simple Pendulum

This is an analytic phase portrait of `E = omega^2/2 - cos(theta)`, with
`-1 <= E <= 3`. Gallery phase selects energy; it is not elapsed pendulum time.
The hand covers the full interval independently of seed. `E = -1` is stable
rest, `-1 < E < 1` gives librations, `E = 1` is the separatrix, and `E > 1`
gives rotations. The status classifies the actual energy and marks its rounded
printed value with `~`.

Contours use `omega = +/- sqrt(2*(E + cos(theta)))`. Libration angles run from
`-acos(-E)` to `acos(-E)`, including both exact zero-speed endpoints. The two
separatrix branches match `+/- 2*cos(theta/2)` on `[-pi,pi]` and are drawn
behind the selected orbit. The fixed speed window `[-3,3]` contains the largest
admitted speed `sqrt(8)`. The left and right angle boundaries are the same point
on the phase cylinder.

The old portrait could leave librations disconnected, clip every rotation,
omit the lower reference branch, classify an actual rotation as a separatrix,
and draw a different energy from its readout. Its smallest available swing was
already over 100 degrees. The arbitrary distorted bob is removed. Tests check
Hamiltonian residuals, known turning angles, both separatrix branches, exact
regime boundaries, reachable small swings, actual rendered connectivity, and
bounded input and surface behavior. Drawing sampled analytic contours does not
assert a physical time integration or estimate the nonlinear period.

Source: [MIT Underactuated Robotics, pendulum orbit calculations](https://underactuated.mit.edu/pend.html).
Implementation and regressions: `crates/core/src/rooms/simple_pendulum.rs`.

### Braess Trap

The directed network has routes `S-A-T`, `S-B-T`, and an optional `S-A-B-T`.
Edges `S-A` and `B-T` cost their flow; `A-T` and `S-B` cost 1; the shortcut
`A-B` costs 0. Demand is a divisible flow, not an integer number of drivers.
Without the bridge, equal outer-route flows give travel time `1 + d/2`.
With it, all demand follows the shortcut only when `d <= 1`. For `1 < d <= 2`,
outer-route flows are `d-1` each and shortcut flow is `2-d`; every used route
then costs 2. These satisfy Wardrop's condition: no infinitesimal driver can
improve by changing route.

The previous formula `2*d` incorrectly extended the all-shortcut regime to
higher demand. At `d = 1.6` it reported 3.2, even though an unused outer route
would cost only 2.6 under that flow. The corrected equilibrium costs 2.
The bridge helps below `d = 2/3`, harms between `2/3` and 2, and ties at the
two boundary demands. This is an equilibrium comparison, not an optimization
of total travel time or a model of live traffic.

Tests independently reconstruct edge loads and all route costs, checking
nonnegative flows, demand conservation, equal costs on used routes, and no
cheaper unused route over the admitted interval. Drawing and status resolve one
seeded scenario; the display compares both bridge alternatives. `~TIE` denotes
a difference below 0.005 at the displayed hundredth precision, not exact equality.
The helper admits `0.5 <= d <= 2`; current hand controls cover `[0.6,1.6]`,
and seeded ambient demand stays within `[0.72,1.2]`.

Source: [Braess, Nagurney and Wakolbinger, On a Paradox of Traffic Planning](https://doi.org/10.1287/trsc.1050.0127).
Implementation and regressions: `crates/core/src/rooms/braess.rs`.

### Wet Oracle: what the picture actually computes

This room evolves and draws a Physarum-inspired scent field and reports its
mass. It does not extract a route, measure route cost, compare a player's route,
or prove optimality. Its copy no longer promises a shortest-path race or a win.
The Tokyo network experiment motivates a biological-network metaphor; it
studied tradeoffs among cost, transport efficiency, and fault tolerance.
It does not validate this field simulation as an optimal-route solver.

Source: [Tero et al., Rules for Biologically Inspired Adaptive Network Design](https://doi.org/10.1126/science.1177894).
The correction is a claims review in `wet_oracle.rs` and catalog copy, not a
validation of biological fidelity. The proposed computational route experience
has its own explicit contract in [Route Lab](ROUTE_LAB.md).

### Henon-Heiles (alpha 18 correction)

The dimensionless Hamiltonian is
`H = (px^2 + py^2 + x^2 + y^2)/2 + x^2*y - y^3/3`, giving
`x' = px`, `y' = py`, `px' = -x - 2*x*y`, and
`py' = -y - x^2 + y^2`. The hand selects `E = 0.05 + 0.15*x + s`,
where the seed offset `s = 0.005*(seed % 5)`. Without a hand, bounded gallery
phase selects `E = 0.08 + 0.08*t + s`; it does not advance physical time.
The combined hand range is `[0.05,0.22]` and the ambient range is `[0.08,0.18]`.

Every orbit starts at `(x,y) = (0,0.1)` with
`px = py = sqrt(E - 7/1500)`, so its Hamiltonian equals the selected energy.
The old initialization instead gave `H = E/2 + 7/1500`: the maximum displayed
`E = 0.22` actually started at about `H = 0.115`, below the escape barrier.
One trajectory owner now supplies the samples and termination used by rendering
and readout. Repeated tuning and equivalent accepted input histories preserve
the experiment. Independent Hamiltonian evaluations check the initialization
to `1e-14`; finite differences of H check the force's sign and components.

The three saddles `(0,1)` and `(+/-sqrt(3)/2,-1/2)` all have `H = 1/6` at
zero momentum. Tests check their stationarity, height and negative Hessian
determinant. The status says `closed` below this energy, `saddle` at it, and
`open` above it. Those labels describe the central well's barriers. An open
barrier neither proves a particular orbit escapes nor classifies it as chaotic.
The printed energy uses `~` to disclose rounding; classification uses the
underlying value. The musical phrase is a metaphor, not a sampled trajectory.

Shared RK4 uses step `0.01` for at most 100 time units. The first sample is at
time zero. A step leaving `|x| <= 3, |y| <= 3`, or producing any nonfinite state
component, ends the calculation before that step is retained. The status gives
the last retained sample's time: `end` means the 100-unit horizon, `box` means
the next numerical step left that spatial domain, and `invalid` means it became
nonfinite. For example, `E = 0.17` reaches the horizon with open barriers,
whereas `E = 0.22` retains samples through time 11.37 before the next step
leaves the box. This is a numerical stopping observation, not a certified escape
time or proof of permanent escape.

Compiled regressions sample 171 energies from 0.05 to 0.22 in increments of
0.001. Their maximum retained-sample `abs(H-E)` is about `2.180e-8`, below the
`1e-7` budget; all sampled sub-barrier orbits reach the full horizon. At
`E = 0.05, 0.12, 0.16, 0.20`, refining steps `0.02, 0.01, 0.005` over four time
units gives successive endpoint-difference ratios from 15.873 to 16.170, and
the final difference is below `1e-9`. Separate full-horizon endpoint checks at
`E = 0.05, 0.08, 0.12` require a difference below `5e-8` when halving the shipped
step. RK4 is not symplectic or exactly energy preserving. These finite fixtures
do not guarantee arbitrary trajectories, parameter values, or long-time
pointwise accuracy; small energy drift alone cannot establish those claims.
Endpoint differences use the maximum absolute component difference in
`(x,y,px,py)`.

The picture fits each retained orbit independently with one physical scale,
the surface's character aspect, and symmetric margins. A unit square's actual
painted extents check equal axis units on both Raster and Canvas. Relative
shape is preserved up to pixel rounding, but different energy settings do not
share a fixed zoom. Surface and input tests check bounded work and coordinates.

Sources: [Henon and Heiles, The applicability of the third integral of motion](https://doi.org/10.1086/109234),
and [Hernandez and Bertschinger, Time-symmetric integration in astrophysics](https://academic.oup.com/mnras/article/475/4/5570/4823139),
section 4.2, equation 56, for the Hamiltonian and examples of distinct regular
and chaotic orbits. The room's error budgets above come from its own numerical
regressions, not a validation of this solver by those papers.
Implementation and regressions: `crates/core/src/rooms/henon_heiles.rs`.

### Van der Pol (alpha 18 correction)

The dimensionless equation is `x' = v`, `v' = mu*(1-x^2)*v-x`.
For `E = (x^2+v^2)/2`, differentiation gives
`E' = mu*(1-x^2)*v^2`: damping supplies energy inside `|x|<1` and removes it
outside. For positive mu, nonzero trajectories approach an attracting orbit;
the exact origin remains an unstable equilibrium. Approaching the same orbit
does not imply synchronization of phase.

The hand selects `mu = 0.2+4.5*x+s` and initial state
`(4*(x-0.5),4*(0.5-y))`, with `s = 0.15*(seed % 6)`, so
`0.2 <= mu <= 5.45`. Horizontal input therefore changes both mu and initial x;
the verb and reveal now disclose that coupling. Without a hand, gallery phase
selects `mu = 0.5+3*t+s` and the start is `(0.1,0)`. The reference always starts
at `(2.5,0)` with the same mu. Both paths share one coordinate frame, with
equal axis units and a zoom fitted to their combined extents. The selected
endpoint remains visible even when that path is the exact equilibrium.

RK4 with step `0.005` replaces Euler. Both paths include time zero and evolve
for at most 100 time units. A nonfinite next state or component magnitude above
50 stops before retaining that step. The status identifies a finite `trace`,
the exact `equilibrium`, or a numerical `limit`/`invalid` stop; its time belongs
to the last retained sample. `A` is half the entire retained x range, including
transients, rather than a certified asymptotic cycle amplitude.

At 70 hand settings, using seeds 0 and 5, seven x values, and five y values,
the largest final energy-balance residual is `4.026e-5` against a `1e-4` budget.
This compares endpoint energy change with composite Simpson quadrature of the
power law. Halving the step gives maximum endpoint component difference
`2.846e-5` against `5e-5`, and half-range difference `5.124e-6` against `1e-4`.
The largest retained component is about 8.222, below the numerical cutoff.
These are sampled endpoint and range checks, not uniform trajectory-error bounds.

Other regressions check the analytic undamped limit, equilibrium, short-time
fourth-order refinement, and five independently computed DOP853 endpoints at
time 100. Those reference calculations agree within `7e-13` when their maximum
step is halved, and a separate degree-16 Taylor solver agrees within `1e-12`.
At mu 0.2, the final 25 units give sampled half-range 2.000413600 and
crossing period 6.298876662. These reject the previous Euler-inflated motion;
they remain finite numerical observations, not exact cycle constants.

Source: [Tedrake, Underactuated Robotics, Van der Pol example and limit cycles](https://underactuated.csail.mit.edu/simple_legs.html),
for the equation, equilibrium exception, and orbital stability distinction.
Implementation and regressions: `crates/core/src/rooms/van_der_pol.rs`.

### Duffing (alpha 18 correction)

The dimensionless model is `x' = v`,
`v' = x-x^3-0.3*v+g*cos(1.2*tau)`, starting at `(0.1,0)`.
Here `tau` is physical model time. Gallery phase selects drive strength, not
elapsed time: without a hand `g = 0.2+0.5*t+s`; with a hand
`g = 0.1+0.8*x+s`, where `s = 0.02*(seed % 7)`.
The combined admitted drive range is `[0.1,1.02]`.

The spring potential `V = -x^2/2+x^4/4` has minima at x = +/-1 and a barrier
of height 1/4 above them at x = 0. For `E = v^2/2+V`, the power balance is
`E' = -0.3*v^2+g*v*cos(1.2*tau)`. Force-gradient and power-law tests independently
check these relationships. Shared RK4 includes a clock coordinate, so each
stage samples the drive at its own physical time. It uses step `0.01` over
120 units, retaining time zero and stopping before a nonfinite next state.

The previous readout evolved only 18 units while the picture evolved 120, and
large motion was labeled `chaos?`. Rendering and readout now use the same
trajectory model. The status reports sampled maximum absolute x and v over
the full retained trace and its last sample's time. At `g = 0.79`, a regression
requires the late position excursion to exceed the first 18 units' maximum by
more than 0.5; an independent calculation gives about 2.004 versus 1.353.
The portrait fits its own extent with equal axis units, so different drive
settings do not share a fixed zoom.

Amplitude is not a chaos diagnostic. At the admitted `g = 0.9`, the room has
`max|x| > 1.5`, while longer calculations approach a response repeating at the
drive period `2*pi/1.2`. Tests sample periods 98, 99, and 100 at 512 and 1,024
steps per period, requiring successive state differences below `1e-8` and
refinement difference below `1e-7`. Independent DOP853 samples also close to
within `1e-10`. This finite counterexample rejects amplitude-based labeling;
it does not prove a global attractor or classify every selected drive.

Across 93 drives spaced by 0.01, all retained states reach the full horizon;
the largest sampled `|x|` and `|v|` are 2.156018 and 2.432530. At five drives,
the largest running energy-versus-work residual is `6.070e-7`, below `2e-6`.
The work uses Simpson quadrature of physical power with a half-step midpoint.
Independent four-unit DOP853 endpoint fixtures give shipped-step errors below
`1.8e-9`; steps `0.02,0.01,0.005` give successive difference ratios
16.141 through 16.422. Long-time pointwise accuracy is not inferred from these
short-time checks, especially where nearby trajectories separate.

Source: [Moon and Holmes, A magnetoelastic strange attractor](https://doi.org/10.1016/0022-460X(79)90520-0),
for the forced double-well model context. That paper does not validate this
room's coefficients, finite numerical paths, or error budgets.
Implementation and regressions: `crates/core/src/rooms/duffing.rs`.

### Gray-Scott (alpha 18 correction)

The reactions `U+2V -> 3V` and decay of V give the model
`U' = Du*lap(U)-U*V^2+F*(1-U)`,
`V' = Dv*lap(V)+U*V^2-(F+k)*V`. The room uses a periodic 48 by 28 lattice,
unit spacing, and the five-point Laplacian, with `Du = 0.16`, `Dv = 0.08`.
Background `(U,V)=(1,0)` surrounds a disk initialized to `(0.5,0.25)`;
variation selects disk radius `4+(seed % 3)`.

The latest hand tunes only feed `F = 0.01+0.08*x` and kill `k = 0.04+0.04*y`.
Repeated tuning and returning to the same rates preserve that initial patch.
Previously the number of hand points changed the seed, so a repeated choice
silently selected a different experiment. Default rates are now fixed at
`F = 0.04`, `k = 0.06`; bounded gallery phase selects observation time
`T = floor(120*t)` for both untouched and tuned fields. Each look replays the
same start at those rates and time.

RK4 with step 1 replaces clipped Euler updates. Tests check reaction
stoichiometry, uniform equilibria, conservation of periodic diffusion's total,
and exact discrete Fourier eigenvalues. An isolated diffusion mode checks
fourth-order temporal convergence against its analytic exponential decay.
Smooth-wave stencil refinement checks second-order spatial accuracy; it is not
nonlinear pattern convergence for the discontinuous seeded patch.

Four nonlinear fixtures at T = 120 require maximum field difference below
`2e-4` when comparing the shipped step with step 0.25, and below `1e-5` for
step 0.5 against 0.25. A separate 75-case probe, five feed values, five kill
values, and all three radii, found maximum terminal difference 0.0001644762.
All saved states in that probe were finite and nonnegative, with observed U
and V in `[0,1]`. These samples neither prove positivity for every admitted
setting nor validate a continuum solution or a long-time pattern class.

The readout measures V's maximum in the same evolved lattice, before display
averaging. One physical scale preserves its unit cell spacing on pixels and
text cells. Each display footprint averages the piecewise constant field by
covered area, then applies the glyph thresholds; averages below 0.08 are hidden.
Each destination is painted once. This removes the previous aspect stretching
and false brightness from overlapping source cells when downsampling. Uniform
fields remain uniform even at exact glyph thresholds, and actual painted seed
extents check physical shape on Raster and Canvas. A visually empty snapshot
can still contain small positive concentrations. Pattern names and a claimed
bifurcation diagnostic are removed.
The small finite lattice illustrates seeded reaction-diffusion; it does not
reproduce a published pattern survey. The musical phrase is a metaphor.

Source: [Pearson, Complex Patterns in a Simple System](https://arxiv.org/pdf/patt-sol/9304003),
equation 2 and its periodic-boundary numerical experiment. Its finite-amplitude
seeded patterns should not be conflated with a demonstrated Turing instability
in this room. Implementation and regressions: `crates/core/src/rooms/gray_scott.rs`.

The four corrected rooms share their fitted coordinate mapping. Its vertical
margin leaves room for App chrome while preserving one scale for numerical
coordinates. A Duffing turning point previously fell at raster row 19 inside
the compact title band. A composed-frame regression now compares every source
curve pixel with the final App frame for six Henon-Heiles, Van der Pol, and
Duffing settings at both supported sizes. `phase_plane.rs` also checks inverse
mapping of fractional display footprints used by Gray-Scott.

## Parametric Studio's planar fit (alpha 19)

In alpha 18, Studio fitted sampled x and y ranges independently. A circle and
the path `(4*cos(t),sin(t))` consequently became the same plotted shape. The
coordinate ranges in CLI and MCP remained correct, but the App, postcards,
and Gallery did not show those ranges.

The shared `PlanarProjection` now fits a sampled planar path with one physical
scale. For an available rectangle of `W` by `H` cells, sampled spans `dx, dy`,
and cell width-to-height ratio `c`, the nondegenerate fit is

```text
s = min((W - 1) / dx, (H - 1) / (c * dy))
screen_x = left + (W - 1)/2 + s * (x - center_x)
screen_y = top  + (H - 1)/2 - c * s * (y - center_y)
```

Raster pixels use `c = 1`; the terminal assumes `c = 0.5` for cells twice as
tall as they are wide.
Actual font proportions can differ. A constant coordinate stays centered and
does not constrain the other axis; a constant pair becomes a centered point.
Undefined samples break the path, including on either side of an isolated
finite point. The expression, window, sound, and capsule remain unchanged.

The implementation centers and normalizes before scaling, so finite opposite
extremes need not overflow and tiny paths are not inflated by an arbitrary
minimum span. The viewport is clipped to the surface before projection.
Fits whose internal spans or scales lose a varying coordinate to underflow
are refused, as are nonfinite scales, instead of returning a distorted path.
Core text and App rendering use this same primitive; room portraits retain
their separately tested margins and inverse display-footprint contract.

Regressions examine actual circle and 4:1 ellipse ink, translated paths,
constant lines and points, gaps, finite extremes, and bounded viewports. App
checks include portrait and landscape rasters, composed keyboard/controller
Studio panels, saved postcards, and Gallery thumbnails. Checking coordinate
ranges alone would miss the original failure.

CLI/MCP parity also preserves the complete canvas, including blank margins.
MCP `plot_expression` returns its actual `width` and `height` beside the plot.
The black-box comparison uses those dimensions: inferring width from the
rightmost ink would incorrectly shrink a centered path before comparing it.

This preserves proportions within each fitted path. It does not establish a
common absolute magnification across separate creations, certify a continuous
curve from finite samples, or make the audio map invertible. Ordinary
`y=f(x)` graph autoscaling remains a separate presentation contract.

## Chua's circuit

The two coordinates on the scope are dimensionless capacitor voltages
`x` and `y`. The inductor current `z` drives the motion in and out of the
plane. In the notation of Fortuna, Frasca and Rizzo, the circuit obeys

```text
dx/dt = alpha (y - h(x))
dy/dt = x - y + z
dz/dt = -14.286 y
h(x)  = (2x - 3 clamp(x, -1, 1)) / 7
```

The characteristic bends at both diode breakpoints. Its inner slope is
`-1/7` and its outer slope is `2/7`. The default dial begins at `alpha = 9`,
the paper's double-scroll setting. [Fortuna, Frasca and Rizzo, equation 3 and figure 5](https://people.eecs.berkeley.edu/~chua/papers/Fortuna03.pdf)

After four units of warm-up, the dim trace follows one orbit for 48 time
units at the initial dial setting. The bright trace continues from that
last state. Over eight more time units it raises alpha by 2.5. Thus the
growing segment shows a circuit whose dial is moving. A horizontal drag
holds a single setting for the trace. The touched readout reports the span
of the visible x samples and counts changes of sign between successive x
samples. Both use the same path as the drawing.

The integrator uses fourth-order Runge-Kutta with a step of 0.02 and a
partial final step when needed. The viewport stays at `|x| <= 3` and
`|y| <= 0.8`. At the first sample outside that window the trace stops.
Leaving this finite voltage window alone cannot establish divergence.

In the November 26 reference tour, every phase started another orbit and
refitted the axes. In Vector at 1x, the top-left 80 by 47 window went from
1,327 lit pixels at frame 91 to black at frame 92. Its one-second peak was
17 red flashes. On the revised tour that window retained visible ink at
every frame. At 240 by 140, every distinct pair of dealt starting voltage
and dial offset measured zero complete regional general or red flashes in
each era at 1x, 2x, 4x and 8x. The default variation gave the same result
at 480 by 280. The measurement excludes hand input and final App composition. [Regional measurement](#regional-flashing-in-automatic-tours)

## Tinkerbell map

The faint dots plot the classic Tinkerbell orbit starting at
`(x, y) = (-0.72, -0.64)`. Its reference settings are `a = 0.9` and `c = 2`.
The stars use the same starting point and fixed axes, with the player's
selected values of `a` and `c`. The first five jumps are connected so the eye
can follow an orbit that leaves after only a few steps. [Ouannas et al., figure 1(a)](https://www.mdpi.com/2076-3417/8/12/2640)

```text
x' = x^2 - y^2 + a x - 0.6013 y
y' = 2 x y + c x + 0.5 y
```

The two quadratic terms together are the complex square of `z = x + i y`.
The remaining terms form a real linear map whose Frobenius norm is below
three throughout the dial range. At radius `r > 4`, the next radius is at
least `r^2 - 3r`. Each later radius grows by at least the same factor
`r - 3 > 1`, so crossing four certifies escape. The status records the first
such step of the computed orbit, even if earlier steps have already left
the camera. Rounding can change how long a chaotic orbit takes to get there.

The reference uses 2,048 iterations. When the selected orbit stays inside
the escape radius for 512 steps, the readout gives the geometric mean of its
sampled horizontal and vertical spans. Eventual boundedness remains open for
that sample. At the default seed, phase 0.45 gives span 1.69 and phase 0.90
escapes at step 27. The former renderer showed the same ellipse for distinct
escaping orbits. The bright drawing now follows the recurrence at both settings.

## Figure Eight Knot

The diagram looks down on a single closed curve. For a parameter `t` around
one turn, its cylindrical coordinates are

```text
r = 2 + cos(2t)
angle = 3t + rotation
z = sin(4t)
```

Two distinct visits to the same point on the page require equal radii and
equal angles modulo a turn. At each of the four crossings, the two heights
are opposite. The lower visits occur at `pi/3 + k pi/2` for `k = 0, 1, 2, 3`,
where `z = -sqrt(3)/2`. A short gap breaks only the lower strand. A bead
following the curve disappears in that gap. Drag sideways to change its
position, and look for the same crossing again when the bead is in front.
Four is the minimum crossing number of the figure-eight knot. Rotating this
particular diagram in the plane preserves all four visible crossings. [Knot Atlas, 4_1](https://katlas.org/wiki/4_1)

## Elliptical billiards

Elliptical Billiard and Whispering Table trace specular reflections on
`x^2 + y^2/b^2 = 1`. For a point `p` on the rim, inward unit direction
`v`, and `Q = diag(1, 1/b^2)`, one root of the ray intersection is zero.
The next hit is `h = p + s*v`, where `s = -2(p.Qv)/(v.Qv)`. Reflect the
direction across the tangent using the normal `Qh`. This avoids a step
through the wall or an offset that makes the ray hit its starting point.

For the unit normal `m = (-vy, vx)` to a flight line, its confocal parameter
is `lambda = mx^2 + b^2*my^2 - (m.p)^2`. It stays constant during one
launch. Below `b^2` the lines touch an inner ellipse. Above it they touch
a hyperbola on the nondegenerate launches available in the room. At the
focal boundary the ray through one focus reflects toward the other.

Elliptical Billiard maps the parameter to the frequency ratio
`2^(lambda - b^2)`. Unison marks the focal boundary. This is a sonification
chosen for the room. From the top of the default table (`b = 0.65`), a
launch 30 degrees from the tangent gives `lambda = 0.25`. At 45 degrees
it gives `0.5`. Regressions check those readings, repeated wall hits,
focus-to-focus reflection, and a return to the same picture and voice.
The room illustrates the classical ellipse example discussed in the
[manuscript introduction](https://github.com/openai/math/blob/fd4aeeb2ee4fc729c18d98444fed42fd0529eeeb/preprints/Rigidity-of-Smooth-Billiards-with-a-Continuous-Caustic-Collar-September-24-2026/build/sections/01-introduction.tex).
The manuscript's converse about a continuous family of caustics lies beyond
a finite trajectory.

## Study depth and numerical readouts

The authored Lissajous treatment in `crates/core/src/study/lissajous.rs` is
shared by the App, CLI, and MCP. Its equations and reference identities are
single-sourced across English and the Japanese draft. The treatment separates
ideal continuous oscillators, their binary64 implementation, the finite drawn
trace, and the audio mapping. Worked examples distinguish a repeated position
from a full-state period, and explain rational closure, an irrational torus
orbit, occupation measure, and approximate recurrence. [Study](STUDY.md)
describes direct access; mathematical depth is not a reward for prior visits.

The source regressions check the stated numerical examples and translation
identity, including equations and reference targets. They do not constitute
formal verification or independent scholarly review of the entire treatment.
The authored Kepler Areas treatment in `crates/core/src/study/kepler_laws.rs`
is English only and is shared by the App, CLI, and MCP. It states the centered
ellipse with the sun at `+a e`, Kepler's equation, equal-time sectors of area
`pi*a*b/6`, and the apsidal speed ratio `(1+e)/(1-e)`. Source regressions
recompute the quoted ratios and the solver residual. They do not constitute
independent scholarly review of the entire treatment.

The authored Golden Angle treatment in `crates/core/src/study/golden_angle.rs`
is English only. It identifies Vogel's polar recipe, proves
`pi*(3-sqrt(5)) = 2*pi/phi^2`, and records that the resting status 137.5 is a
one-decimal rounding. Source regressions recompute those identities. They do
not constitute independent scholarly review of the entire treatment.

The authored Fermat Spiral treatment in `crates/core/src/study/fermat_spiral.rs`
is English only. It states `r^2 = a^2 theta`, identifies the two opposite signs
of `r` with the room's two arms, and derives the equal-area identity between
successive turns. Source regressions recompute those identities. They do not
constitute independent scholarly review of the entire treatment.

Other rooms retain their existing explanation and notes until a comparable
Mathematics treatment is authored.

Times Tables, Lissajous, Gray-Scott, Standing Wave, Bayes Update, and Smith
Chart expose their existing measurements through `NumericReadout`. Grading uses channel identity rather than an English
label's position. Their existing decimal quantization, sampled challenge
ranges, seeds, tolerances, and scores are retained, including Standing Wave's
half-percent rounding. A missing or duplicate channel refuses instead of
silently selecting another number. A challenge also checks its room identity.
Route Lab supplies cost channels. Elliptical Billiard gives its confocal
parameter a fresh channel ID so an old launch-angle index cannot be graded
as a caustic. Other rooms can use the status-text compatibility parser.
[Rosetta](ROSETTA.md) owns that migration boundary.

## Route Lab: exact finite street costs

The opening example fixes depot A and deliveries B, C, and D. Open undirected roads
are AB=1, AC=2, BC=2, CD=2, and editable BD in 1..9. There is no AD road.
Screen length does not determine cost. Every tour includes the return to the
depot and expands each shortest-path leg into actual open streets; a walk may
revisit a junction or pass another delivery before its chosen service order.

Core validates positive integer costs, unique non-looping roads, distinct
required stops, connectivity, and declared work bounds before comparison.
Dijkstra settles equal-cost junctions by identifier and records real settling
and relaxation decisions. Nearest-neighbor is a feasible heuristic. A complete
two-edge pass with no negative delta proves local optimality for that exchange
family, while the separate subset recurrence certifies the global optimum for
the immutable finite integer-cost problem. An edit builds a new metric and
comparison, preserving only the selected stop order as a candidate.

At BD=3, the three tours up to reversal cost 9, 8, and 11. Greedy chooses 9;
an exchange saves one unit. At BD=5, greedy is optimal, so the room does not
teach that greed is always wrong. The live parameter voice measures current
cost divided by exact optimum and reaches unison at an optimum; this is a
declared detour ratio, not a claim that routing mathematics supplies a tuning.

`route.rs` tests use independent Floyd-Warshall distances and exhaustive stop
permutations, then check the actual expanded road sum and every exchange delta.
Scaling, relabeling, edited and removed roads, tied alternatives, malformed and
unreachable inputs, and the largest admitted problem are covered. A fixed
counterexample has a two-edge local optimum of 46 and global optimum of 44.
`route_workbench.rs` separates structural admission from feasibility so an edit
can retain unreachable deliveries or too few stops for a tour. A closed road
keeps its authored identity and cost but is absent from search. Every changed
edit and undo advances a checked revision and clears stale playback. Imported
trace cursors must match the canonical network digest as well as the revision;
their settling and relaxation events are regenerated, and the final result is
revealed only at completion. Cursor movement changes presentation, not the
amount of mathematical work performed. The digest is consistency binding,
not authorship or custody evidence.

Room, native input, shared wire adapter, CLI process, and MCP followable-next
regressions cover the native room and custom street-network continuation. Solver
correctness does not establish learning or enjoyment.

The full recurrence and primary references to Dijkstra and Held-Karp are in
[Route Lab](ROUTE_LAB.md). Implementation and regressions:
`crates/core/src/route.rs`, `crates/core/src/route_workbench.rs`, and
`crates/core/src/rooms/route_lab.rs`.

## October 2026 review: expanding maps and flashing

Scope: Tent Map, Coupled Tents, Angle Doubling, Gauss Map, and Ricker Map, the
Rule 30 postcard, a precision check of Baker's Map, Arnold's Cat Map, and the
Smale Horseshoe, and the photosensitivity sweep that three of these rooms
failed. The three failures and two of the defects below share one cause: a
chaotic room redrew a re-seeded orbit every frame, and binary floating point
quietly changed what that orbit was.

### Expanding maps in binary floating point

A map whose slopes are powers of two is computed exactly in binary. Doubling
`x`, or forming `2(1 - x)`, shifts one significant binary digit out and none
in, so the machine's orbit of a seed is the exact orbit of the dyadic rational
`odd / 2^k` that the seed rounded to, and it reaches `0` after exactly `k`
steps. For a double in `[1/2, 1)` that is at most 53 steps, and one more per
halving below. At `mu = 2` the tent map's density strip put 1,986 of its 2,000
samples at exactly 0, where the true invariant density is uniform.

`crates/core/src/numerics.rs` now has one iterator for maps of the unit cube,
`MapOrbit`, with two modes. The exact mode is plain arithmetic, for a room whose
subject is the digits. The dithered mode adds a deterministic nudge of at most
`d = 2^-44` (about `5.7e-14`) to each coordinate after every step, reflected
back into the cube and keyed by the room's seed. That is a pseudo-orbit with
error `d` per step. For a uniformly expanding circle map with expansion
`lambda > 1`, such as angle doubling, a true orbit lies within
`d / (lambda - 1)` of it at every step, and Coven, Kan and Yorke prove that the
tent map at slope 2 has the same shadowing property, so there the picture is
the orbit of a real seed next to the one asked for. Elsewhere the claim is
statistical, and each room checks its picture against an exact invariant.

Tests check the stored-digit oracle directly: for seven seeds, digit `k` of
the exact doubling orbit equals bit `k` of the integer `odd` from the double's
own bit pattern, and the orbit is 0 from step `k` on and never before. The
dithered tent orbit stays within `d (2^k - 1)` of the exact one for 40 steps,
the bound that follows from the map being 2-Lipschitz, and a plain slope-2 orbit
from 0.3 is 0 from step 60 while the dithered one never touches 0.

Sources: Coven, Kan and Yorke, Pseudo-orbit shadowing in the family of tent
maps, Trans. Amer. Math. Soc. 308 (1988), for shadowing in the tent family, and
IEEE 754-2019 for the 53-bit binary64 significand. Implementation and
regressions: `crates/core/src/numerics.rs`.

### Tent Map

`T(x) = mu min(x, 1 - x)`. Ambient play sets `mu = 1.5 + 0.5 t + s` and a hand
sets `mu = 1 + x + s`, with seed offset `s = 0.02 (seed mod 5)`, clamped to
`[0.5, 2]`. Both the end of the ambient sweep and a full drag reach `mu = 2`
exactly. At `mu = 2` every point has two preimages, each through a branch of
slope 2, so Lebesgue measure is invariant and the density is uniform. For
`1 < mu <= 2` the attractor is the core `[T(T(1/2)), T(1/2)]`, which is
`[mu (1 - mu/2), mu/2]`.

The cobweb and the density strip now use the dithered iterator. Regressions
take the room's own 2,000 density samples at `mu = 2` for four keys: none is 0,
the Kolmogorov-Smirnov distance to uniform is below the one percent critical
value 0.036, and every tenth of the interval holds between 150 and 250 of an
expected 200 samples. At `mu = 1.5, 1.7, 1.9, 2` the samples stay inside the core to `1e-12`
and come within 0.01 of both ends. Source: Lasota and Mackey, Chaos, Fractals,
and Noise (Springer, 1994), for the tent map's invariant density.
Implementation: `tent_map.rs`.

### Coupled Tents

`x' = (1 - eps) T(x) + eps T(y)` and `y' = (1 - eps) T(y) + eps T(x)`, with
`T(u) = 2 min(u, 1 - u)`. A gap `x - y` across the diagonal becomes
`(1 - 2 eps)(T(x) - T(y))`. Because `|T'| = 2` everywhere, every synchronized
orbit multiplies a small gap by the same `2 (1 - 2 eps)`, so the transverse
Lyapunov exponent is exactly `ln 2 + ln |1 - 2 eps|`, zero at `eps = 1/4`.
Because `|T(a) - T(b)| <= 2 |a - b|` for every pair, the gap also obeys
`|gap'| <= 2 |1 - 2 eps| |gap|`, so for `1/4 < eps < 3/4` every start locks,
not only nearby ones. The admitted couplings stay below 0.6.

The old picture joined 300 iterates by chords, which are not trajectories. In
plain floating point a locked pair is the pure tent map, so it ran out of digits
and sat at the origin: at `eps = 0, 0.24, 0.30, 0.35` frames alternated between a
square of chords and a dot. Its status called the pair synchronized whenever the
mean gap was below 0.05, so at `eps = 0.24`, below the threshold, the collapse
to the origin (mean gap about `1.9e-14`) read as `sync`.

The room now burns in 200 steps, bins 4,000 dithered steps per frame, and plots
each occupied cell once at a log-density level relative to the busiest cell, so
locking reads as a loss of dimension rather than a surge of light. The nudges
are independent per coordinate, so they cannot manufacture a lock: a gap they
open shrinks only where the exponent is negative. Ambient coupling breathes
`eps = 0.35 (1 - cos 2 pi t) / 2 + s`, crossing the threshold twice per cycle
with no jump at the wrap. The status prints the exact exponent and `LOCK`,
`FREE`, or `EDGE` from its sign. Near the threshold the picture is genuinely
slow: just above it the gap shrinks two percent a step, and just below it the
fold keeps knocking the gap down while it grows four percent a step, so the
cloud hugs the diagonal without settling (on-off intermittency).

Regressions measure the growth of a `1e-6` gap over 10 steps from four starts
and match the formula within `1e-3` at `eps = 0, 0.1, 0.2, 0.3, 0.4`. For four
seeds, the settled gap is below `1e-11` at `eps = 0.27, 0.3, 0.35, 0.5`, the
mean gap exceeds `1/9` (a third of the uncoupled `1/3`) at
`eps = 0, 0.1, 0.15`, and at `eps = 0.24` it exceeds 0.01. The locked cloud lies
within one cell of the drawn diagonal, and locking moves whole-frame luminance
by less than 0.05.

Source: [Fujisaka and Yamada, Stability theory of synchronized motion in
coupled-oscillator systems](https://doi.org/10.1143/PTP.69.32), Prog. Theor.
Phys. 69 (1983). Implementation: `coupled_tent.rs`.

### Angle Doubling

`theta -> 2 theta mod 1` reads one binary digit of the seed per step, and the
machine's orbit is exact: the stored seed `odd / 2^k` is 0 after `k` steps. The
step dial stopped at 48 for a hand and 42 ambient, so this was never seen. Both
now reach 64. When the stored digits run out within the steps drawn, the digit
strip marks the place, a ring marks 0 on the circle where the orbit now stays,
and the status says so, for example `digits ran out at 53` for the ambient seed
0.4 at the end of each cycle. That is the room's own reveal made visible: the
digits were always in the starting number, and the machine kept only 53 of them.

Two geometry faults are corrected. The graph samples were plotted at 45 percent
of the height while the graph was drawn full height, so they did not lie on it;
the graph now occupies the top band the samples use. Under a hand the status
read a different start angle from the picture; both now use the same one. A
test reconstructs `k` from the double's bits independently for four hand seeds
and the ambient end, and the digit strip of 0.8125 reads `1101` then zeros.
Implementation: `doubling_map.rs`.

### Gauss Map

`G(x) = 1/x - floor(1/x)` sends `[0; a1, a2, ...]` to `[0; a2, a3, ...]`: the
orbit is the shift of the continued-fraction digits. Rationals have finite
expansions, so their orbits end at 0. Almost every orbit is distributed by
the Gauss density `1 / ((1 + x) ln 2)`, and its Lyapunov exponent is
`pi^2 / (6 ln 2)`, about 2.37 per step, so a plain floating-point orbit is
faithful for only about 15 steps.

Three defects are corrected. Phase moved the seed, so each frame redrew a
different 180-leg cobweb. The step sent 0 to 0.5, inventing a `0 <-> 0.5` cycle,
and the postcard seed 0.4, whose stored value begins `[0; 2, 2, ...]`, fell into
it. The graph was one polyline joined across the jumps at `x = 1/k`.

A visit now keeps one irrational seed, chosen by the variation seed from six
defined by their digits: `pi - 3` (OEIS A001203, tabulated), `e - 2`
(`[0; 1, 2, 1, 1, 4, 1, 1, 6, ...]`), the golden conjugate (all 1s, a fixed
point), `sqrt 2 - 1` (all 2s, a fixed point), `sqrt 3 - 1` (alternating 1, 2, a
two-cycle), and `tanh(1/2)` (`[0; 2, 6, 10, 14, ...]`). The phase adds one leg
per fourteenth of the cycle, up to 15. Each drawn point is evaluated backwards
from at least 40 following digits, the stable direction, so there is no error
amplification and even the all-ones expansion is fixed below `1e-16`. A hand's
seed is a double, and every double is rational: Euclid's algorithm on its
stored `odd / 2^k` gives its digits exactly, and when they run out within the
drawn legs an end mark sits at `x = 1/a_last` and the status says
`ENDS: RATIONAL`. A hand at the middle gives 0.5 = `[0; 2]`, which ends after one
leg. Near a simple fraction the stored digits include a huge one, printed in
scientific form; that digit is real, and it measures how close the seed is to
the fraction. The graph is drawn branch by branch, and the Gauss density is a
faint guide along the bottom.

Regressions check that each digit rule evaluates to its constant within
`1e-15`; that for every drawn leg `floor(1/x_n)` is the digit and
`frac(1/x_n)` is `x_(n+1)`; the fixed points and the two-cycle; hand-worked
Euclid for 0.5 and 0.375 = `[0; 2, 1, 2]`; that the stored 0.37 begins like
37/100 and ends; that the guide integrates to 1 within `1e-9`; and that the
transfer operator `sum_k rho(1/(k + x)) / (k + x)^2` returns `rho(x)` within
`1e-9` at five points, a direct check of invariance.

Sources: Corless, Continued fractions and chaos, Amer. Math. Monthly 99
(1992), for the map, its invariant density and exponent;
[OEIS A001203](https://oeis.org/A001203) and
[OEIS A003417](https://oeis.org/A003417) for the digits of `pi` and `e`.
Implementation: `gauss_map.rs`.

### Ricker Map

`x' = x exp(r (1 - x))`. Taking logs, `ln x(n+1) - ln x(n) = r (1 - x(n))`, so
over `N` generations the mean population is `1 + (ln x(0) - ln x(N)) / (r N)`:
along any orbit that stays bounded and away from 0 the boom and bust average
to the carrying capacity exactly. The hump's peak is `e^(r - 1) / r` at
`x = 1/r`; no population exceeds it after one generation, and the attractor
lies in `[f(peak), peak]`. The fixed point `x = 1` is stable for `0 < r < 2`.

The old picture redrew 200 three-segment legs from a fixed seed every frame. Its
axes were `[0, 2.5]` by `[0, 3]`, so the corner line it drew as the diagonal was
`y = 1.2 x`, and for `r` above about 3.3 the peak (3.02 at 3.3, 4.02 at 3.7) was
clamped onto the frame edge.

The room now uses equal axes `[0, M]`, with `M` five percent above the highest
peak in the current mode's whole range, fixed for the mode so nothing is clamped
and the axes never breathe. It burns in 300 generations and draws the last 16
legs faded by age, and a strip of the last 48 generations as bars on the same
scale. The strip's lit area is proportional to the mean population, which the
identity pins near 1, so its light holds steady while every bar booms and busts.
Ambient `r = 1.5 + 2 (1 - cos 2 pi t) / 2 + s` breathes with no jump at the wrap.

Regressions check the identity within `1e-9` over `10^5` generations at seven
rates, the mean within `1e-3` of 1, and the strip's 48-generation mean within
its bound `ln(peak / f(peak)) / (48 r)`. The peak is checked at `1/r`, and for
five seeds and 101 rates in each mode every drawn population lies strictly
inside the axes. The strip's light varies by less than 15 percent from
`r = 1.6` to 3.5. The status labels' boundaries at 2 and 2.7 were not re-derived
in this review; 2 is the exact loss of stability, 2.7 is an approximate onset of
chaos.

Source: [Ricker, Stock and recruitment](https://doi.org/10.1139/f54-039),
J. Fish. Res. Board Can. 11 (1954). Implementation: `ricker.rs`.

### Rule 30 postcard

The earlier ambient tour swept eight rules. At postcard phase 0.5 it rounded
to the fifth, Rule 54, so the gallery image showed the wrong automaton. The
postcard is now phase 0, Rule 30, and a test compares its center column with
[OEIS A051023](https://oeis.org/A051023) for 36 rows; Rule 54's column repeats
`1, 1, 0, 0` instead. The room's near-black accent is a separate color question
left to the room-color rulings.

### Baker, Cat Map, and Horseshoe: checked, no collapse

The same digit loss could hide in any room that doubles a coordinate. None of
these three iterates deep enough for it. Baker's Map doubles `x` at most 16
times from grid points `(2i + 1)/96`. The Cat Map applies its inverse at most
13 times; both directions stretch by at most `(3 + sqrt 5)/2`, so rounding near
`1e-16` stays below `1e-10`. The Horseshoe folds at most six times from rows
`(2i + 1)/112`. Each room has a regression comparing its deepest floating-point
iterate with exact integer arithmetic on the same rationals, within `1e-9`,
`1e-9`, and `1e-12` respectively, over every grid point. A few grid points are
themselves dyadic, `3/96 = 1/32` for one, and their true orbits do reach 0 in
a few steps; the exact oracle agrees, so that is the mathematics and not the
machine. Implementation: `baker.rs`, `cat_map.rs`, `horseshoe.rs`.

### The photosensitivity sweep of automatic room images

The whole-frame check uses three flashes per one-second window as its budget.
WCAG 2.3.1 also accounts for the area that flashes. A whole-frame average
can conceal a concentrated flash. The sweep used to sample 30 frames a second at normal speed and called that the
fastest a face advances a room. The App presents 60 frames a second and a
player can double its speed up to eight times. The core now owns those numbers
(`ROOM_CYCLES_PER_SECOND`, `MAX_TIME_SCALE`, `APP_FRAMES_PER_SECOND`), the App
reads them, and the sweep renders one full cycle per room at the App's normal
speed and frame rate, 200 frames, and measures every speed on the doubling
ladder by taking every first, second, fourth, or eighth frame cyclically.
For each step it checks every starting position on that sampled cycle.

At 60 frames per second, a window includes the sample at each end of its
60 frame intervals. A gradual brightness rise is one leg. Pairing that rise
requires a qualifying fall. For example, the luminances 0.00, 0.15, 0.10
and 0.25 contain two rises of at least 0.10, but the only intervening fall
is 0.05. They contribute zero complete flashes.

Before this review, at 30 frames and 1x, `gauss-map`, `coupled-tent` and
`ricker` peaked at 7, 5 and 4 flashes a second. At 60 frames and 1x they peaked
at 22, 15 and 5, because each frame was a fresh chaotic picture. After the
corrections all three measure 0 at every speed through 8x, and so do Tent Map,
Angle Doubling and Logistic Orbit; their whole-frame luminance moves by at most
0.12 across a cycle (Tent Map) and 0.04 or less for the rest. The worst-case
sweep found five rooms over the budget at 8x that the old regime missed.
`logistic-orbit` drew a 200-leg cobweb from phase-driven parameters, the same
defect, and peaked at 7 a second; it now draws 32 legs, each within about
`1e-6` of the stated seed's true orbit, checked at `r = 4` against the closed
form `sin^2(2^n theta)`. Pickover's former four-flash measurement differed
between builds. Its per-frame auto-fit magnified narrow orbits. The map has
an invariant bound: `z' = sin(x)` gives `|z| <= 1`, so both other coordinates,
sums of terms bounded by one, stay in `[-2,2]`. The projection now keeps those
bounds instead of refitting each frame; an independent first-iterate check
locks the scale, and the unchanged sweep passes through 8x. There is no
substitute spiral or reset geometry. `cellular-automata`, `julia`, and
`lambda-map` were over the budget only at 8x, because each picture's
whole-frame brightness turned by more than a tenth
more than once per cycle and 8x runs 2.4 cycles a second. The 4x ceiling held
them until the tours themselves changed.

The cellular tour now orders its eight notable rules by increasing luminance
at this raster (90, 18, and 60 together, then 150, 110, 54, 30, 105) and
climbs that staircase once per cycle. A dealt seed rotates the staircase,
which still drops only once. Julia walks `c` along the real axis from the
disk at 0 out to 0.7885, past the cardioid's rightmost point at 1/4, so the
filled set shrinks once instead of dipping around a circle. Lambda walks real
lambda from 0.4 to 0.9 with imaginary part 0.25. Past about 1.0 that portrait
brightens again, so a dealt seed shifts the segment by at most 0.08 and stays
on the falling side. A nonzero seed also shifts the viewport by
`(seed % 7) * 0.002`, at most 0.012, and that shift does not change with
time. Seeds 0 through 34 are every pair of the two shifts. A dealt Julia
seed shifts both components by less than 0.01, so that walk stays parallel
to the real axis. A hand can still
drag either fractal. While the button is down, Lambda replaces the segment
and Julia only offsets `c`. The sweep does not poke, so that drag is not
part of the certificate. An output-mix or loopback beat can also plant a
hand point. The default room-bed source does not. The same sweep, including
the visualizer's largest pump and phase nudge, now records no general or
red failure for every cellular rotation, every pair of Lambda's dealt
shifts, and Julia at the catalog seed and at its largest dealt offset. The known-over list
is empty. On this measurement, every catalog room's automatic tour is
inside the budget through 8x.

The automatic room image now passes through each visual era before the sweep
samples general and red flashes. Vector used to switch abruptly from black
to a boosted beam at luma 40. A smooth narrow ramp feeding the old boost
still sent The Magnet over budget at normal speed. The new beam subtracts a
black level of 16 from each channel and rescales the rest to full white
before the usual bloom. This preserves the geometry of fine lines as their
brightness changes.

Starting at frame zero alone hid an 8x failure in Clifford and De Jong. Both
rooms were fitting their axes to the observed extrema at each phase. A compact
orbit could grow to fill the screen just because its viewport contracted.
Clifford now uses `|x| <= 1 + |c|` and `|y| <= 1 + |d|`. Each coordinate of
the De Jong map is a difference of two trigonometric terms in `[-1,1]`, so
its fixed square is `[-2,2]` on both axes. Equal scales preserve the shape
of each orbit as the parameters change. In the sweep before the linear-red revision, across the distinct dealt
variations, Clifford measured zero general and red flashes throughout. De Jong's worst
general peaks at 1x, 2x, 4x and 8x were 1, 1, 2 and 3. Its red peak was zero.

In that same revision at 480 by 280, the general flash peaks for The Magnet at 1x, 2x, 4x and 8x
were 0, 1, 1 and 2 in every era. Interference measured zero throughout. Both rooms measured zero
red flashes across the same runs. These are whole-frame measurements of the
automatic room raster, before App overlays and display effects.

The catalog-wide whole-frame sweep uses a 240 by 140 reference raster.
GPU frames are not a separate series. Julia's GPU path uses the same `c`. Speeds between the
doublings, which the App's typed console and the Life room's wheel can set,
are held to the last certified doubling rather than measured as their own
series. The music visualizer's largest pump and phase nudge are folded into
the sweep at that certified speed: the App clamps both into the same phase
step, so neither path can outrun the series the sweep already measured.
Source: [WCAG 2.2, Understanding Three Flashes or Below
Threshold](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold).
Implementation: the sweep in `crates/core/src/registry.rs`.

### Regional flashing in automatic tours

A whole room can keep a steady average while one corner pulses. The regional
report measures mean light and color in overlapping rectangles on the same
240 by 140 raster. Each rectangle spans roughly a third of the width and
height (80 by 47 pixels). Origins advance 20 pixels horizontally and 11
vertically, with an extra origin wherever needed to reach the far edge.
The general and red series are measured for each fixed rectangle over time.
Taking the brightest rectangle independently at each frame would conflate
different places and could manufacture a flash.

This approximates the field size in the W3C reference geometry. Screen size,
scaling and viewing distance determine how much of a player's vision it
actually occupies. The regional mean also differs from the area undergoing
a qualifying transition at the same time. A fifth of a field pulsing from
black to white changes its mean by 0.20. Conversely, a third of a field
changing by 0.15 changes its mean by only 0.05, below the general 0.10
threshold. Both examples assume a steady background. A count above three
is a reason to inspect the room. A count below it does not establish WCAG
conformance. [W3C reference geometry and area criterion](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html)

The nightly report samples the default variation in every visual era and the
1x, 2x, 4x and 8x playback speeds. `numinous access --room <id>` reads
the recorded overages offline. The regional baseline tracks changes to the
pictures separately from the whole-frame speed cap. The report covers
automatic tours before App composition. A separate flag records a region with two or three
flashes in each of five successive one-second windows of the repeating tour. Adjacent windows
share their endpoint sample and measure disjoint frame intervals.
It records sustained activity and does not change the speed cap. Scripted
gestures and beats have their own report below. Post-processing and the
area of contiguous pixels flashing together remain open. [App-frame measurement work](https://github.com/blisspixel/numinous/issues/473)

For the red series, both the saturation ratio and the chromaticity use
mean linear-light RGB. The screen sums the channel table entries exactly
and tests whether red is at least four times the sum of green and blue.
This includes a region with a 4:1 ratio at the 0.80 boundary even when
averaging each channel first would round below it.
The sRGB color (200, 60, 0) has a red fraction of
0.769 in encoded channels and 0.927 after linearization. Against pure blue
its relative luminance differs by only 0.083, while its CIE 1976 UCS
chromaticity differs by 0.428. Alternating these colors exercises the red
threshold independently of the brightness threshold.

The W3C working definition supplies the saturation threshold (at least
0.80) and the chromaticity distance (over 0.20). Numinous also needs a
rule for locating turns on a sampled two-dimensional path. It follows the
chord from the last turn until the next step points back along that chord
(negative dot product). Two qualifying chords can make a flash when they
oppose each other and at least one endpoint is saturated. A bent path may
turn at different samples when read backwards, so the screen takes the
larger count witnessed in either direction. Both chords must exceed 0.20.
It assigns black the origin
for this calculation because black's chromaticity is undefined.
[W3C color equations and transition definition](https://www.w3.org/WAI/WCAG22/Understanding/three-flashes-or-below-threshold.html)

On the November 26 reference run, the earlier and revised screens measured
the same 5,696 combinations of room, era and speed. General peaks over three
fell from 301 combinations to 245 after requiring opposite brightness changes.
With the earlier time window and red transition rule, the linear-light color
calculation raised red overages from 3 combinations to 10. Measuring opposing
color chords raised that to 17. Including the last frame interval raised it
to 18. That final crossing was Figure Eight Knot in Vector at 2x.
Summing the channel entries exactly and reducing proportional RGB totals
to the same chromaticity exposed one further overage, for 19 in all.
The 8-bit Collatz tour reached 4 at 2x. Without this reduction, numerical
roundoff could turn a change in intensity at constant hue into a color reversal.
In Chua's Vector era at 1x, the regional red peak was 17, while its general
peak was zero. That result flags color changes for inspection even when the
average brightness is steady.
[Regional room follow-up](https://github.com/blisspixel/numinous/issues/487)

In the follow-up, the highest 8x red-peak regions for Collatz, Collatz
Tree, Sierpinski Arrowhead, Slingshot and Slope Rider each went completely
black during part of the tour. Among their nonblack states, no pair reached
the screen's chromaticity-distance threshold. A warm accent landing in a
small, previously empty rectangle was enough to register a color transition.
Changing the five room accents kept the same geometry and timing. The
figure-eight diagram kept its copper ink and redrew the crossings instead.

Across the default catalog, all regional red peaks were within three after
these room changes. Regional brightness peaks still exceeded three in some
tours. The offline lookup lists those rooms, eras and speeds. The bounds of
the measurement, including its treatment of black, remain the same.
[Room-by-room investigation](https://github.com/blisspixel/numinous/issues/487)

Rabinovich-Fabrikant was on that brightness list in Vector and Modern at 8x.
The picture fitted each frame to that frame's own extrema, so an escaping
orbit filled the raster. The flow is integrated with classical fourth-order
Runge-Kutta, step 0.01, for 6000 steps. Past phase 0.55 of the parameter
walk the orbit leaves any bounded window, and a step of 0.001 agrees. The
automatic tour stops at that phase. Gamma there is about 0.89, in the
classic gallery neighborhood near 0.87. The projection keeps one fixed
window, x in [-2.05, -0.20] and y in [-0.45, 2.65], so a later hand that
leaves the window is clipped instead of rescaling the picture. On the
regional report the room measures zero general and red flashes in every era
through 8x. The scripted drag still records a general overage, and the
interaction lookup holds that measurement.

Ikeda was on that brightness list in every era, including 13 general flashes
per second in Vector and Modern at normal speed. The map's attractor changes
scale by about a factor of seven along the automatic tour, and each frame
was fitted to its own extrema, so a compact island filled the raster. The
first half of that walk alternates a large orbit with a compact island, and
Linux measured 4 general flashes per second at 4x in Vector and Modern from
that alternation. Walking the compact half through the far end still measured
6 general flashes per second at 8x in every era. The automatic tour now stays
in the classic neighborhood, from a=1, b=0.9 to a=1.01, b=0.895. The
projection keeps one window, x in [-1.80, 6.80] and y in [-2.95, 7.45]. On
the regional report the room measures zero general and red flashes in every
era through 8x. The scripted drag and both beat patterns also stay inside
the budget. A hand can still leave the window. The axes stay fixed, so that
escape is clipped.

Function Painter was on that brightness list in every era at 8x, at 5 general
flashes per second. The automatic tour stepped through the rack of maps and
swung the constant's imaginary part through a full turn. The tour now holds
one map, `z^2+c` on the default seed, and walks the constant one way, real
part from -0.4 to -0.1 and imaginary part from -0.6 to 0.6. The regional
report measures zero general and red flashes in every era through 8x. The
scripted drag still switches maps as the hand moves, and the interaction
lookup keeps that general overage of 8.

Logistic Map was on that brightness list in the 8-bit era at 8x, at 5 general
flashes per second. The automatic tour glided the left edge from r = 2.5 to
r = 3.5, and 8-bit posterization of that glide strobed. The tour now holds
the full cascade, then takes one step into the zoomed chaos, r from 3.5 to 4.
On the regional report every era measures at most 2 general flashes per
second at 8x, and zero red flashes. The scripted drag remains a general
overage of 4. Dense beats and the red reading on that drag fall inside the
budget. The hand still seeds the population.

Chladni was on that brightness list in every era. Phosphor measured 5 general
flashes per second at 8x, and EightBit, Vector, and Modern measured 4 at 4x
and 8 at 8x. The automatic tour stepped through all twelve mode pairs inside
one cycle. It now takes one step per cycle, from the variation's pair to the
next pair. On the default seed that is (1, 2) then (1, 3). The regional
report measures zero general and red flashes in every era through 8x. The
scripted drag and both beat patterns also stay inside the budget. The hand
still tunes every mode.

To reproduce the comparison, run the following at each revision and keep
the resulting `.agent/qol/regional-flash.csv` from each checkout. Match rows
by room, era and speed. Each row reports both peak counts and their locations.
[Historical baseline](https://github.com/blisspixel/numinous/blob/1e57073c75e966049f99328117cca46aae437065/crates/core/src/registry/regional_baseline.rs)

```sh
python3 scripts/run-exact-test.py --package numinous-core --lib --ignored \
  registry::regional_report::automatic_room_regional_flash_report
```

### Scripted input and flashing

The input report starts every room at seed zero. It draws four seconds at
60 frames a second, including both endpoints, at 240 by 140 in every era and
at requested speeds of 1x, 2x, 4x and 8x. The room's speed cap still applies.
It follows each fixed region through consecutive
frames. Joining the end back to the start would invent a change of picture.

For the drag, the pointer travels across the horizontal centerline and back
every half second. The core room sees a down event followed by moves. The
App smooths some dial gestures and has dedicated renderers for Mandelbrot's
camera and Life's live board. For the beat traces, synthetic bass, midrange,
treble and onset values offer a point on every frame or on each beat at
240 BPM. These values enter after frequency-band analysis. The report applies the phase pump and nudge
and draws the resulting trail with the room's `render_poked` path. The dense
trace runs twice, with and without spacing the points. Both runs retain the
same limit on trail length and skip consecutive duplicate points.

`numinous access --room <id>` lists peaks above three general or red flashes
in any one second across the measured regions, whole image, eras and speeds.
Its beat entries use the spaced runs. The nightly CSVs retain the other
readings, the number of points offered and accepted, and the region where
each peak occurred. These are core room responses. In the App, GPU Julia
reads the musical trail and CPU rooms read the player's input history.

In the earlier Rule 30 display the horizontal hand chose an elementary rule.
At 1x the automatic tour counted zero regional flashes. Scrubbing the rule across
the dial reached 30 brightness flashes in one second in both the whole image
and a region. Each frame moves one fifteenth of the width, so the dial
changes the rule number by 17. That flips the output for an empty
neighborhood every frame. Slowing the room clock leaves this gesture
unchanged. At 1x in Vector, the previous Interference display reached 21 regional
brightness flashes and Halvorsen reached 12 regional red flashes during the drag.
[Original readings and room changes](https://github.com/blisspixel/numinous/issues/494)

The revised centerline sweep counted zero whole-frame and regional general
and red flashes in these three core rooms at the reference size. A separate
CPU App replay includes hand easing, HUD and era treatment with sound muted.
Rule 30's four-second drag previously reached 16 whole-frame and 17 regional
brightness flashes in one second. The trip through drag, settle and release
reached 18 in a region. Halvorsen and Interference reached four and six
regional brightness flashes during the App drag. In the revised App replay
all three drag counts were zero. Rule 30 reached two during release, also
the peak on its hands-off control. Post-processing, physical displays and
other hand paths remain outside this comparison.

Spacing the dense beat requests changes which points the room receives.
Burning Ship's peak regional red count fell from ten to one. Lorenz's peak
regional brightness count rose from eleven to fifteen. The spaced core
Julia trace reached four whole-frame brightness flashes. The hardware
Julia replay below uses a different beat sequence, phase and speed.
The lookup retains overages in the spaced response.

The timing of those samples also matters. The old App spent a beat nudge
after drawing and then applied the next tick's bass pump before drawing
again. In the 8x musical trace, adjacent pictures advanced as much as 0.058
cycles while the 60 Hz allowance was 0.04. The App now spends the pump and
the pending nudge together on the tick that draws their result. Phase
advance and flash count are measured separately.

The App waits at least one third of a second between soft beat points from
output mix or loopback. A held hand takes priority. Reduced motion suppresses
new musical points. On a Radeon 780M, an alternating bass and midrange
sequence through the Julia shader and App compositor at 0.25x in 8-bit
started at phase 0.44. In two seconds the old rule accepted 24 points and
the new rule accepted six. The regional peaks fell from six general and
five red flashes in one second to one general and two red. The whole-image
brightness peak fell from four to one. The whole-image red peak was zero
in both runs. Other phases, gestures, displays and GPU effects can produce
different pictures.

A separate App test holds Times Tables at one pointer position and grades a
seeded Munch board with a wrong bite. In every era it compares the held
room with and without the meter. On the Munch board it also switches the
grade's screen shake on and off at both motion settings. The meter alternates
between empty and full bands for one second.
The full-motion Munch jolt changed fourteen frames. The meter alone and the
jolt alone each counted zero flashes. Together, the meter and reduced-motion
feedback edge reached one regional brightness flash in 8-bit, Vector and
Modern. The whole-frame and regional red peaks stayed at zero throughout.
This samples those particular scenes before optional GPU post-processing.

### Reading a rule, a fringe and a trajectory

**Rule 30.** A held hand chooses the elementary rule with
`round(255*x)`. Each live cell in the held diagram has its own mark. Read
the table from neighborhood 111 to 000. A rule's low bit decides what an
empty neighborhood does next. Rules 90 and 110 still evolve on the same
72-cell ring. The selected view shows 40 generations. The hands-off tour
starts from one live cell and grows Rule 30.

**Interference.** Two coherent, in-phase, equal-amplitude sources illuminate
a line screen. At a point on the screen let `r1` and `r2` be the distances
from the sources and let `lambda` be their common wavelength. The normalized
intensity is `(1 + cos(2*pi*(r1-r2)/lambda))/2`. Equal paths give the
central maximum. The graph and shaded strip sample this expression across
the screen. The marker reads the intensity at three quarters of the way
across. A horizontal drag sets source separation and a vertical drag sets
screen distance. Wavelength belongs to the variation. The far-field
spacing in `sin(theta)` is a separate quantity from the distance between
peaks on this finite screen. [MIT Optics, lecture 15 on interference](https://ocw.mit.edu/courses/2-71-optics-spring-2009/c5c982b1fe835b982df0090dbd528d39_MIT2_71S09_lec15.pdf)

**Halvorsen Attractor.** Each coordinate obeys a cyclic version of
`dx/dt = -a*x - 4*y - 4*z - y*y`. Viewed along the (1,1,1) axis, cycling
the coordinates rotates the picture by 120 degrees. The dotted reference
samples a trajectory at `a = 1.27`. The bright launch begins at the same
state. Horizontal motion changes the damping and vertical motion selects
the duration from two to six time units. The dotted reference retains samples
from time 10 through 80. Both paths use fourth-order Runge-Kutta steps of
0.01 and fixed display axes. The held readout gives the retained time and the
geometric mean of the launch's x and y coordinate ranges.
Integration stops before keeping a coordinate with magnitude above 25.
That numerical stop does not establish divergence of the continuous flow.
[J. C. Sprott's equations and reference parameter](https://sprott.physics.wisc.edu/chaos/symmetry.htm)

## What remains open

Independent mathematical review before 1.0 remains unstaffed. The rest of the
catalog still needs the same equation-to-experience scrutiny, especially
continuous flows using Euler steps or clamps, special-function normalization,
physical-time versus normalized-phase displays, and geometry with hardcoded
aspect factors. New quests should use audited relationships and adversarial
contrast cases. Neither the test count nor line coverage closes this review.

The concrete alpha 17 queue, Henon-Heiles, Gray-Scott, Van der Pol, and
Duffing, is addressed by the alpha 18 corrections above. These reviewed
examples still need independent mathematical review before 1.0, and the wider
catalog remains open. Better time integration alone cannot validate a room's
control design, visible geometry, sound mapping, or learning claim.

Studio's alpha 17 synchronization gap is corrected in alpha 18: fresh App
formulas start with the shared `a = 1`, and explicit quarter-step or reset
actions change one parameter used by picture, live melody, postcard, capsule,
and MIDI. Imported non-quarter values and windows remain exact until changed.
The gallery clock cannot retune the expression. Graph and paired-program App
regressions compare the live SoundSpec and actual exported MIDI with the saved
creation across gallery phases, and check edits, no-ops, preview ownership,
repair, and leave/return. Recipe morphs require identical old and new numerical
settings, so they cannot display an old formula evaluated in a different domain.

This is parameter agreement, not an invertible correspondence between music
and geometry. Parametric audio maps `y(t)`, normalizes a finite sample of its
range, and retains the MIDI limits in `STUDIO.md`. Auto uses a presentation
clock and does not establish audio phrase alignment. Continuous parameter
sweeping remains separate audio-transport work.

Parametric Studio's independent-axis distortion is addressed by the alpha 19
correction above. General graph framing, sampling density, sound-to-geometry
interpretation, and visible absolute coordinate scales remain distinct review
questions; a corrected circle does not close the Studio review.

---

## Frontier rooms and recent invariants (2026-12-21)

Nine newly added rooms pair classical exact theorems with bounded numerical or
combinatorial checks in `crates/core/src/oracles.rs`. Where a room also points
to `github.com/openai/math` manuscripts (Families 028, 076, 087, 158, 354,
and 369), those Lean-formalized 2026 preprints are explicitly framed as work
under community review rather than settled textbook literature:

- **Two Strands (`two-strands`):** distinct 3D curves project identically onto `z = 0` at `yaw = 0` (exact projective shadow coincidence) while parallax `yaw != 0` separates depth across all three visual representations.
- **The Noperthedron (`noperthedron`):** compares Prince Rupert's cube (which admits a straight passage of positive clearance) against the Steininger and Yurkevich 90-vertex centrosymmetric polyhedron (August 2025), verified to refuse sampled straight passage tunnels (`min_margin <= 0`).
- **The Lonely Runner (`lonely-runner`):** tests exact modular track separation against the `1/n` loneliness threshold across small tight cases and conjecture-family profiles (`openai/math` Family 028 context, 2026 preprint under review).
- **Mahler Volume (`mahler-volume`):** evolves origin-symmetric convex `L^p` unit balls and their polar duals under area-preserving `SL(2, R)` shears while verifying exact classical 2D Bourgain-Milman / Santalo product bounds (`8 <= |K||K^o| <= pi^2`; `openai/math` Family 087 context).
- **Torus Soap (`torus-isoperimetric`):** tracks exact candidate area phases on the flat cubic 3-torus `T^3` across geodesic balls (`A_ball`), flat cylinders (`A_cyl`), and parallel coordinate slabs (`A_slab = 2`) with sharp phase crossovers (`openai/math` Family 354 context).
- **Gaussian Moat (`gaussian-moat`):** runs exact bounded BFS over Gaussian primes from `(1, 1)`, demonstrating connected component growth at step norm `<= sqrt(2)` and finite-moat trapping at small bounds (`openai/math` Family 158 / component-bound context).
- **Moser Spindle (`moser-spindle`):** checks the 7-vertex, 11-edge unit-distance graph (`count_proper_colorings(3) == 0`, proving chromatic number of the plane `>= 4`) beside the Eisenstein norm-7 7-coloring Honeycomb (`<= 7`) over `R^2`.
- **Ultraflat Polynomials (`littlewood-ultraflat`):** checks exact Parseval unit-circle mean-square energy (`E|P|^2 = N`) for `{-1, +1}` Rudin-Shapiro sequences and optimal Barker-13 aperiodic autocorrelation sidelobes (`|c_k| <= 1`; `openai/math` Family 076 context).
- **Hot Spots (`hot-spots-eigenmode`):** evaluates the fundamental Neumann disk eigenfunction `u_1(r, theta) = J_1(j'_{1,1} r) cos(theta - alpha)`, checking `J_1'(j'_{1,1}) = 0` (`< 1e-12`), strictly nonzero interior gradients, boundary-maximal temperature, and exact discrete rectangular Neumann Laplacian residuals (`openai/math` Family 369 context).

---

## Verified mathematical oracles

`crates/core/src/oracles.rs` gathers twenty-four primary-cited executable
oracles that test live `numinous-core` rooms, Pleccative arithmetic, games,
Studio analyzers, score exports, photosensitivity checks, and Cairn framing on
every CI run, with a plain 80-column receipt (`format_oracle_receipt`) and
structured CLI output via `numinous oracles [--json]`:

| Oracle ID | Core target | Invariant verified |
|---|---|---|
| `times-tables-cusp-count` | `rooms/times_tables` | Modular chord envelope has `k - 1` cusps with live readouts |
| `mandelbrot-escape-lightness` | `fractal` | Interior holds stage; smooth escape palette rises monotonically in luminance |
| `fifteen-parity-invariant` | `fifteen` | Solvability matches even parity of `(inversions + blank row from bottom)` across 32 deals |
| `nim-sprague-grundy` | `nim` | Every winning N-position moves to `XOR == 0` |
| `buffon-needle-crossing` | `rooms/buffon_needle` | Crossing probability `2L / (pi * D)` with active room readout |
| `coupled-tents-lyapunov` | `rooms/coupled_tent` | Transverse Lyapunov exponent crosses zero at exact coupling `eps = 1/4` |
| `studio-harmonic-slope` | `graph_slope` | Symbolic derivative `a*cos(a*x)+1/3` matches central difference to `< 1e-6` |
| `studio-lissajous-closure` | `path_closure` | Rational `3:2` certifies Periodic; irrational `1:sqrt(2)` certifies Aperiodic |
| `midi-a440-zero-bend` | `midi` | 440 Hz encodes to MIDI key 69 with centered 14-bit pitch bend 8192 |
| `musicxml-measure-conservation` | `musicxml` | Every 4/4 measure sums to 1,920 divisions with barline ties preserved |
| `photosensitivity-wcag-budget` | `photosensitivity` | WCAG 2.3.1 detector rejects `> 3/s` strobe and accepts steady luminance |
| `cairn-semiprime-roundtrip` | `cairn` | Grid dimensions are prime (`area = p * q`) and decode losslessly |
| `hackenbush-game-tree` | `hackenbush_oracle` | Independent exhaustive game tree matches dyadic value on zero, negative, color swap, and `G + (-G)` |
| `shared-bit-half-perimeter` | `shared_bit` | Collinear interior keeps cost `1.0` (distinct from duplicate point); equilateral hits `1.5` (`3:2`) with 6-way permutation invariance |
| `pleccative-three-ray-eisenstein` | `pleccative` | Ray-pair arithmetic preserves commutativity, unit-ray failure, and `Z[omega]` cancellation onto the 42-tree graph |
| `two-strands-shadow-coincidence` | `rooms/two_strands` | `z = 0` shadow projection agrees while nonzero parallax separates strands |
| `noperthedron-refuses-rupert-passage` | `rooms/noperthedron` | Prince Rupert cube clears while Noperthedron passage margin stays nonpositive |
| `lonely-runner-separation-bound` | `rooms/lonely_runner` | Tight and frontier runner speed profiles clear `1/n` track separation |
| `mahler-volume-bounds` | `rooms/mahler_volume` | Convex-dual area product holds `8 <= |K||K^o| <= pi^2` across `SL(2, R)` shears |
| `torus-isoperimetric-phases` | `rooms/torus_isoperimetric` | Flat `T^3` minimal surface area transitions across ball, cylinder, and slab phases |
| `gaussian-moat-island-bounds` | `rooms/gaussian_moat` | Connected `(1, 1)` Gaussian-prime BFS island matches exact bounded connectivity |
| `moser-spindle-chromatic-bound` | `rooms/moser_spindle` | 7-vertex Moser spindle rejects all 3-colorings while Eisenstein mod-7 tiling stays conflict-free |
| `littlewood-parseval-barker` | `rooms/littlewood_ultraflat` | Rudin-Shapiro Parseval mean-square energy equals `N` and Barker-13 sidelobes stay `<= 1` |
| `hot-spots-neumann-eigenmode` | `rooms/hot_spots_eigenmode` | `J_1'(j'_{1,1}) = 0` (`< 1e-12`), interior gradient > 0, rim maximal, and discrete Neumann residual `< 1e-12` |

### Interval enclosures, Linear Operators, Conjectures, and Deterministic Transcendentals

- **Pure-Rust `libm` core (`crates/core/src/fmath.rs`):** routes transcendental operations (`sin`, `cos`, `sin_cos`, `tan`, `atan2`, `sinh`, `cosh`, `tanh`, `powf`, `powi`, `exp`, `ln`, `cbrt`, plus `f32` helpers) through pure-Rust IEEE-754 `libm`, enforced by `clippy.toml` `disallowed-methods` so orbits, attractors, and spectral checks replay identically across OS targets.
- **Verified interval arithmetic (`crates/core/src/interval_math.rs`):** closed outward-rounded `Interval64` endpoints (`next_down` / `next_up`) compute exact quadratic range images for the logistic map and Henon ensemble-divergence witnesses exported by `numinous oracles --json` (`intervalWitnesses`), separating declared box enclosures from universal proofs.
- **Matrix & Eigen-Operator lab (`crates/core/src/matrix_lab.rs`):** exact 2x2/3x3 trace, determinant, discriminant-classified eigenvalues, real eigenvectors, closed-form 2x2 SVD (`sigma1`, `sigma2`, right angle, principal axes), stability/orientation taxonomy, prediction grading, and structural interval sound (`numinous matrix`, MCP `matrix_lab`).
- **Conjecture & Counterexample bench (`crates/core/src/conjecture.rs`):** fail-closed evaluation of bounded Lonely Runner speeds (`2..=12`, threshold `1 / n`) and Littlewood `{-1, +1}` polynomials (`2..=64`, crest factor, Rudin-Shapiro ratio, Golay merit factor, max sidelobe), tagged `bounded-empirical-check-not-universal-proof` (`numinous conjecture`, MCP `conjecture`).

