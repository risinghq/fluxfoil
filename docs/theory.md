# Theory

A run goes from counts to flux in five steps: the area of each peak, the
efficiency of the detector, the activity of each monitor, its reaction rate and
the flux that explains the rates.

## Peak area

The peak of a line is the highest point within 2 keV of its place on the energy
scale, after smoothing three channels with the weights 1, 2 and 1. Its full
width at half maximum, FWHM, is measured between the half-height crossings. The
region to sum reaches 1.5 FWHM to each side.

When another line of the same nuclide falls so close that its region or
continuum would touch this one, the region grows to hold both, and their
intensities are added.

The continuum under the peak goes from the mean of the $n_L$ channels on the
left to the mean of the $n_R$ on the right, four on each side unless the
[input](input.md#detector) says otherwise. It falls in proportion to the counts
summed so far, because the step under a peak comes from the photons of the peak
itself. With $G$ counts in a region of $n$ channels, and $L$ and $R$ counts in
the channels of each side, the variance of the net area is

$$u^2 = G + \left(\frac{n}{2}\right)^2
\left(\frac{L}{n_L^2} + \frac{R}{n_R^2}\right)$$

A net area below three standard uncertainties is not accepted as a peak.

A file of peak areas skips these steps. The area of a line is the nearest one
within 2 keV.

## Efficiency

The source gives one point per line, $\varepsilon = C / (I A)$, from the count
rate $C$ at the start of the count, the intensity $I$ and the activity $A$ on
that date. The points are fitted with

$$\ln \varepsilon = \sum_k c_k \left(\ln \frac{E}{500\ \mathrm{keV}}\right)^k$$

weighted by the uncertainties of counting and intensity. The degree is 3, or
less when that would leave no point to spare. When the points scatter more than
those uncertainties explain, with a reduced $\chi^2$ above 1, the uncertainty of
the curve grows to cover the scatter. Above 4 there is a warning.

The certificate shifts the whole curve at once. Its uncertainty is kept apart
from the fit and stays common to every monitor, so it does not average out.

The curve is used from the lowest to the highest line of the source and 1 keV
beyond.

## Coincidence summing

Most nuclides emit several photons in one decay. When two of them reach the
detector together, it records one pulse with the sum of what they leave, and a
full-energy peak loses a count or gains one. The share $k$ of the counts that
stays in a peak depends on the detector and the decay scheme, not on the
activity. It is calculated when the input gives the size of the
[crystal](input.md#detector), and the efficiency and the activity use
$C / k$ in place of $C$. Without the size nothing is corrected, so the source and
the monitors belong far enough from the detector for the loss to be small.

The daughter reaches level $i$ directly in $f_i$ of the decays. It leaves by
transition $ij$ in a share $b_{ij}$ of the cases, with $\alpha_{ij}$ conversion
electrons per photon. Each transition is missed or fully caught with the chances

$$m_{ij} = b_{ij} \left(1 - \frac{\varepsilon_t}{1 + \alpha_{ij}}\right), \qquad
c_{ij} = \frac{b_{ij}\, \varepsilon_p}{1 + \alpha_{ij}}$$

where $\varepsilon_p$ is the peak efficiency at its energy and $\varepsilon_t$ the
total efficiency, the chance that the photon leaves any energy at all. Three
sums over the paths through the levels follow:

- $U_i = f_i (1 - 2 \varepsilon_t(511)\, p_i) + \sum_h U_h m_{hi}$, how often level
  $i$ is reached with nothing seen before. $p_i$ is the share of positron decays
  in $f_i$.
- $Q_j = \sum_k m_{jk} Q_k$, the chance that nothing is seen after level $j$, with
  $Q = 1$ at the end of the decay.
- $S_{ij} = c_{ij} + \sum_k c_{ik} S_{kj}$, the chance that all the energy between
  two levels is caught, in one photon or in several.

With $N_i$ for how often level $i$ is reached at all,

$$k_{ij} = \frac{U_i\, S_{ij}\, Q_j}{N_i\, c_{ij}}$$

A level that lives longer than 10 µs ends the event, and what follows it is
another one.

The total efficiency comes from the geometry: a point source on the axis of a
germanium cylinder, behind the aluminium window and the dead layer. For each
direction it is the chance to pass both and then interact in the crystal, with
the attenuation of germanium and aluminium without coherent scattering. Its
relative uncertainty is set to 15 %. The efficiency curve and the shares depend
on each other, so they are calculated in turn until both settle.

Left out are the angular correlation between photons, X-rays, a source with a
size or off the axis, and the hole of a coaxial crystal.

## Activity

The activity at the start of a count of real time $t_r$ and live time $t_l$ is

$$A = \frac{N}{\varepsilon I t_l} \cdot \frac{\lambda t_r}{1 - e^{-\lambda t_r}}$$

for a net area $N$ and a decay constant $\lambda$. The second factor is the
decay during the count. The lines of a monitor are averaged with the inverse of
their variances as weights. A line more than three standard uncertainties from
the mean raises a warning.

The reaction rate per target atom follows from the activity at the end of an
irradiation of length $t$ on $n$ atoms:

$$R = \frac{A_{end}}{n \left(1 - e^{-\lambda t}\right)}$$

The product is taken to decay only by its own half-life. Isomers that feed it,
such as Sc-46m and Co-60m, count as part of the capture, and the loss of target
and product atoms to the neutrons is ignored.

## Self-shielding

A monitor absorbs neutrons before they reach its inside. Its size and
composition give one factor for thermal neutrons and one for the resonances.

The thermal factor is the mean flux inside the monitor over the flux outside,
for neutrons that arrive from every direction and are absorbed along straight
paths:

$$G_{th} = \frac{1 - \langle e^{-\Sigma \ell} \rangle}{\Sigma \bar\ell}$$

where $\ell$ is the length of a path through the monitor, averaged over the
neutrons that enter it, and $\bar\ell$ is its mean. A foil is a slab without
edges, a wire a cylinder without ends. $\Sigma$ is the absorption of all the
elements in the monitor, averaged over a Maxwellian spectrum:

$$\Sigma = \Sigma_0 \frac{\sqrt\pi}{2} \sqrt{\frac{293.59\ \mathrm{K}}{T}}$$

Scattering inside the monitor is left out.

The resonance factor is the curve of
[Martinho, Gonçalves and Salgado (2003)](https://doi.org/10.1016/S0969-8043(02)00313-5),
also printed in [Sublet et al. (2013)](https://arxiv.org/abs/1309.7178):

$$G_{res} = \frac{1 - A_2}{1 + (z / z_0)^p} + A_2, \qquad
z = \Sigma_{tot}(E_{res})\, y \sqrt{\Gamma_\gamma / \Gamma}$$

with $A_2 = 0.060 \pm 0.011$, $z_0 = 2.70 \pm 0.09$ and $p = 0.82 \pm 0.02$. The
length $y$ is 1.5 times the thickness of a foil, the diameter of a wire or the
radius of a sphere. $\Sigma_{tot}(E_{res})$ is the peak of the target's
resonance at rest. The curve holds for one resonance, so the factor is averaged
over the resonances of the target with their share of the resonance integral as
weights.

Factors found another way replace both when the input gives them.

## Flux

The flux is thermal, or epithermal and proportional to $1/E^{1+\alpha}$ above
0.55 eV. This is the Høgdahl convention. The rate of a monitor is

$$R = G_{th}\, g\, \sigma_0\, \varphi_{th} + \varphi_{epi} \left[
G_{res} \frac{I_0 - 0.429 \sigma_0}{\bar E_r^{\alpha}} +
\frac{0.429 \sigma_0}{(2\alpha + 1)\, 0.55^{\alpha}} \right]$$

with energies in eV. $\sigma_0$ is the capture cross section at 2200 m/s, $g$
its Westcott factor, $I_0$ the resonance integral above 0.55 eV and $\bar E_r$
the effective resonance energy. The two terms in the bracket are the resonances
and the tail of the 1/v cross section, and only the first is self-shielded.

- $\varphi_{th}$ is the conventional thermal flux: the density of thermal
  neutrons times 2200 m/s.
- $\varphi_{epi}$ is the epithermal flux per unit of $\ln E$ at 1 eV.

Two monitors determine both fluxes for a given $\alpha$. Three or more can fit
$\alpha$ as well, between -0.45 and 1. The fit is by weighted least squares,
with weights from every uncertainty that enters the rate or its prediction. The
rates can admit more than one $\alpha$. The best solution is reported, and a
warning names any other whose $\chi^2$ is within 9 of it.

Monitors tell the two fluxes apart by their ratio $I_0 / \sigma_0$, so a set
needs both ends of it: Au-197 or Zr-96 with a high ratio, and Mn-55, Co-59 or
Sc-45 with a low one.

## Cadmium covers

A cadmium cover stops the thermal neutrons, so a monitor under it measures the
epithermal flux alone:

$$R_{Cd} = F_{Cd}\, \varphi_{epi} \left[ \ldots \right]$$

with the same bracket as above. The convention puts the cut-off at 0.55 eV, for a
cover 1 mm thick around a small sample
([Trkov 2005](https://www-nds.iaea.org/naa/rcm1/NucReacNAA.pdf), section 2.3). The
transmission factor $F_{Cd}$ corrects for what the cover does above it. For most
nuclides it is 1. It is 0.991 for Au-197, as in the measurements of Farina Arbocco
et al. (2014) in [EXFOR 23260](https://www-nds.iaea.org/nrdc/exfor-master/entry/2/23260.txt).
A nuclide with a resonance where cadmium has one can be far from 1, such as Cd-114
with 0.40 in the same entry. The factor is an input for that reason.

A test compares the ratio of the rates without and with a cover to those that
Trkov lists for the Thetis reactor, in his Table 3.

## Fast flux

A threshold reaction needs neutrons of about 1 MeV or more. Each monitor alone
gives

$$\varphi_{fast} = \frac{R}{\bar\sigma}$$

where $\bar\sigma$ is the mean cross section over the spectrum of the neutrons
that thermal fission of U-235 emits. The result is the flux of unmoderated fission
neutrons that would cause the rate. The real spectrum at a position differs from
that of fission, so monitors with different median energies disagree. The median
energy is the one above which half of the reactions happen in the fission
spectrum.

The monitors together give the spectrum. It is the one closest to that of fission
that explains their rates, in 18 groups from 0.1 to 20 MeV:

$$\varphi_g = e^{a + s_g} \chi_g, \qquad
\frac{R_m}{\bar\sigma_m} = e^a \sum_g w_{mg}\, e^{s_g}$$

$\chi_g$ is the fraction of fission neutrons in group $g$, and $w_{mg}$ the
fraction of the reactions of monitor $m$ that happen there in the fission
spectrum. The level $a$ is free. The shape $s_g$ starts at zero with an
uncertainty that says how far a real spectrum is expected to be from fission:

- a standard deviation of 0.5 above 1 MeV, which grows below by 0.5 for each
  decade of energy, because moderated neutrons collect there;
- a correlation of $e^{-d^2 / 2}$ between two groups, with $d$ their distance in
  $\ln E$ divided by 0.7, because a spectrum changes smoothly.

The solution is by generalised least squares on the logarithms of the rates. With
one monitor it is the fission spectrum at the level of that monitor. A reduced
$\chi^2$ above 4 raises a warning.

The reported fast flux is that of the neutrons above 1 MeV. Its uncertainty
includes the part of the shape that the monitors leave open, which the budget
lists as the shape of the fast spectrum. That part is large without a monitor
that reacts near 1 MeV, such as In-115(n,n'). Nickel, iron and aluminium react
from 2 MeV up, and in a moderated spectrum the flux they give above 1 MeV tends
to be too low. The groups below 1 MeV rest mostly on the assumed shape.

The fast flux does not enter the fit of the other two.

Some products have a second origin, which the calculation leaves out:

- Mn-56 also comes from capture in Mn-55. Iron with traces of manganese gives too
  high a rate for Fe-56(n,p).
- Na-24 also comes from capture in Na-23, so Al-27(n,a) needs aluminium free of
  sodium.
- Sc-46 also comes from Ti-47 by (n,np), and from capture in Sc-45.
- Co-58 comes partly through Co-58m, with a half-life of 9 hours. Count nickel a
  few days after the irradiation, when it has decayed.

## Uncertainty

Every value carries its derivative to each input it came from. Inputs that two
monitors share, such as the certificate or an efficiency coefficient, therefore
stay correlated through to the flux. The shares that `run` prints are the parts
of the variance that belong to one input.
