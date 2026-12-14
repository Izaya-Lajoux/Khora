# Bibliography

This page lists the publications that Khôra takes
as the reference of the state of the art for its numerics,
ranked by the authority that each holds on one aspect.
The [numerics](architecture/numerics.md) page, the
[galaxy](specification/galaxy.md) page and the
[decisions](../decisions/) cite them.

| Rank | Meaning |
| --- | --- |
| 1 | Founding or summary reference, widely cited, behind codes in production |
| 2 | Peer-reviewed method in use, authoritative on one aspect |
| 3 | Recent result, preprint or single domain, to confirm before it decides alone |

Within an aspect, a reference of a higher rank prevails
over a reference of a lower rank,
and a measurement on the qualification machine
prevails over both.

## Hierarchical time

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [Springel and others, 2021, GADGET-4][gadget-4] | Hierarchical time integration in a production code |
| 1 | [Hairer, Lubich and Wanner, 2003][hairer] | The Störmer–Verlet method and energy over long times |
| 2 | [Pelupessy, Jänes and Portegies Zwart, 2012][pelupessy] | Individual steps from hierarchical splitting, conservation of momentum |
| 2 | [Saha and Tremaine, 1994][saha-tremaine] | Symplectic individual steps for planetary systems |
| 2 | [Makino and others, 2006][makino-2006] | Time-symmetric block steps, energy error as a random walk |
| 2 | [Farr and Bertschinger, 2007][farr-bertschinger] | Variational integrators with block steps in powers of two |
| 2 | [Hernandez and Bertschinger, 2018][hernandez-bertschinger] | Errors of time-reversible adaptive integration |
| 2 | [Rein and Spiegel, 2015, IAS15][ias15] | Brouwer's law reached over a billion orbits |
| 2 | [Weinberger, Springel and Pakmor, 2020, Arepo][arepo] | Hierarchical gravity in a production code |
| 2 | [Quinn and others, 1997][quinn] | Adaptive leapfrog with individual steps |
| 3 | [Hernandez and Dehnen, 2024][hernandez-dehnen] | Reversible multiple steps for close encounters |
| 3 | [Reversible time-step adaptation, 2023][reversible-2023] | Smoothed criteria of the step for few bodies |
| 3 | [FROST, 2021][frost] | Hierarchical fourth-order symplectic integration on graphics cards |
| 3 | [Momentum-conserving individual steps, 2017][hhs-2017] | Hierarchical splitting with individual steps |
| 3 | [Assessing hierarchical splitting, 2020][hhs-2020] | Hierarchical splitting for collisionless systems |
| 3 | [Grazier and others, 2004][grazier] | Brouwer's law for multistep integrators |

## Rounding and reduced precision

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [Goldberg, 1991][goldberg] | Floating-point arithmetic |
| 2 | [Croci and Giles, 2022][croci-giles] | Stagnation at small steps, stochastic rounding |
| 2 | [Connolly, Higham and Mary, 2021][connolly] | The definition of stochastic rounding and its probabilistic backward error |
| 2 | [Hopkins and others, 2020][hopkins] | Stochastic rounding in solvers of ordinary differential equations |
| 2 | [Energy conservation in molecular dynamics, 2012][md-energy] | Drift of energy from round-off in binary32 |
| 3 | [Climate modelling in low precision, 2021][climate-2021] | Deterministic and stochastic rounding in a climate model |
| 3 | [Climate change modelling at reduced precision, 2022][climate-2022] | Stochastic rounding over long simulations |
| 3 | [Stagnation in floating-point summation, 2026][stagnation] | Stagnation with random numbers of limited precision |
| 3 | [Mikaitis, 2020][mikaitis] | Stochastic rounding by the addition of random bits |
| 3 | [Mixed-precision numerics, 2024][survey] | Survey of mixed precision in science |
| 3 | [Mixed-precision spectral elements, 2026][mixed-cfd] | Binary32 storage with binary64 accumulation |
| 3 | [GENGA on consumer cards, 2023][genga-consumer] | Binary32 forces against binary64 in an N-body code |

## Positions and reference frames

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [GADGET-4, integer positions][gadget-4-integer] | Integer coordinates in a production code |
| 2 | [Abacus, 2021][abacus] | Binary32 offsets from the centres of cells |
| 2 | [Ishiyama, Fukushige and Makino, 2009, GreeM][greem] | Subtraction before conversion to binary32 |
| 2 | [Axelsson and others, 2017][axelsson] | Dynamic frames of reference from a planet to the universe |
| 2 | [Fu and Hanson, 2007][fu-hanson] | Power scaled coordinates |
| 3 | [TPIC, 2026][tpic] | Integer cell index with a binary32 position in the cell |
| 3 | [Mixed-precision smoothed particle hydrodynamics][sph-relative] | Cell-based relative coordinates |
| 3 | [Baert, 2013][baert] | Morton codes of three indices by masks and shifts |

## Gravity

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [Barnes and Hut, 1986][barnes-hut] | The tree in N log N operations |
| 1 | [Greengard and Rokhlin, 1987][fmm] | The fast multipole method |
| 2 | [Dehnen, 2000][dehnen-2000] | A momentum-conserving tree |
| 2 | [Dehnen, 2002][dehnen-2002] | A hierarchical method of order N |
| 2 | [Dehnen, 2014][dehnen-2014] | The fast multipole method for stellar dynamics |
| 2 | [Potter, Stadel and Teyssier, 2017, PKDGRAV3][pkdgrav3] | The fast multipole method with adaptive steps on graphics cards |
| 2 | [Bédorf, Gaburov and Portegies Zwart, 2012][bedorf] | A tree entirely on the graphics card |
| 2 | [Yokota and Barba, 2011][yokota-barba] | Tree against fast multipole method by accuracy |
| 3 | [JZ-FMM, 2026][jz-fmm] | The fast multipole method native to the graphics card |
| 3 | [Treecode2, 2026][treecode2] | A root cell shifted at random to restore invariance |
| 3 | [Adaptive fast multipole methods on graphics cards, 2012][afmm-gpu] | Binary64 against binary32 in a fast multipole method |

## Coupling of scales and reproducibility

| Rank | Reference | Authority on |
| --- | --- | --- |
| 2 | [Fujii and others, 2007, BRIDGE][bridge] | A star cluster inside its galaxy |
| 2 | [Oshino, Funato and Makino, 2011][p3t] | Direct and tree forces by distance |
| 2 | [Davis and Bigelow, 1998][davis-bigelow] | Consistency between levels of resolution |
| 2 | [Salmon and others, 2011][random123] | Counter-based random numbers |
| 2 | [Steele, Lea and Flood, 2014][splitmix] | The SplitMix64 mixing of 64-bit keys |
| 2 | [Ahrens, Nguyen and Demmel, 2015, ReproBLAS][reproblas] | Sums independent of their sequence |
| 3 | [Enzo-N, 2024][enzo-n] | Star clusters and their galaxy on graphics cards |

## Generated galaxy

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [Bennett, 1982, The calculation of astronomical refraction in marine navigation][bennett-1982] | Refraction of the Earth's atmosphere from the apparent altitude |
| 1 | [Bland-Hawthorn and Gerhard, 2016, The Galaxy in context][bland-hawthorn-gerhard] | Structural and kinematic parameters of the Milky Way, with their uncertainties |
| 2 | [Crumey, 2014, Human contrast threshold and astronomical visibility][crumey-2014] | The limiting magnitude against the brightness of the sky |
| 2 | [Feng and others, 2019, PEXO][pexo] | Refraction by integration through a spherical atmosphere |
| 2 | [Binney and Vasiliev, 2023, Self-consistent models of our Galaxy][binney-vasiliev-2023] | A model of the Milky Way in equilibrium, from distribution functions of the actions |
| 2 | [Eilers and others, 2019][eilers-2019] | Circular speed of the Milky Way from 5 to 25 kpc |
| 2 | [Gaia Collaboration, Smart and others, 2021, The Gaia catalogue of nearby stars][gaia-nearby-stars] | Colours, magnitudes and luminosity functions of the stars within 100 pc of the Sun |
| 1 | [Sanders and Binney, 2016, a review of the ways to estimate actions][estimating-actions] | The accuracy of the ways to compute actions, orbit integration through a generating function first |
| 2 | [Sanders and Binney, 2014, Actions, angles and frequencies for numerically integrated orbits][o2gf] | A generating function fitted to an integrated orbit |
| 3 | [Binney, Wright and Vasiliev, 2025][agama-tori] | Tori that give an orbit at any date in an axisymmetric potential |

## Performance and energy

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [Horowitz, 2014, Computing's energy problem][horowitz] | Energy of moving data against energy of computing |
| 1 | [RFC 8878, Zstandard][rfc-8878] | A lossless compressed format independent of the platform |
| 2 | [Bédorf and Portegies Zwart, 2014][bedorf-2014] | Group walks of a tree along a space-filling curve |
| 2 | [Haar and Aaltonen, 2015][gpu-driven] | Culling and draw commands written on the graphics card |
| 2 | [Rust Performance Book, build configuration][perf-build] | Link-time optimisation across crates |

## Light and colour

| Rank | Reference | Authority on |
| --- | --- | --- |
| 1 | [W3C, CSS Color Module Level 4][css-color-4] | CIE XYZ as the meeting point of spectra and colour spaces |
| 1 | [Ciddor, 1996][ciddor] | Refractive index of air by wavelength, temperature, pressure and humidity |
| 1 | [Wilkie and others, 2014][hero-wavelength] | Hero wavelength sampling in production image synthesis |
| 1 | [Gordon and others, 2023][dust-extinction] | Extinction by Milky Way dust from 912 Å to 32 µm as a function of R(V) |
| 1 | [Camps and Baes, 2020, SKIRT 9][skirt] | Monte Carlo radiative transfer through dust, as a reference |
| 2 | [Kutz and others, 2017][spectral-tracking] | Unbiased free paths in chromatic heterogeneous media |
| 2 | [Hillaire, 2020][atmosphere-rendering] | Atmospheres of planets from the ground to space in real time |
| 2 | [Wyman, Sloan and Shirley, 2013][cie-fits] | Analytic fits of the CIE 1931 colour-matching functions |
| 1 | [Pharr, Jakob and Humphreys, pbrt, fourth edition][pbrt-spectra] | Stratified wavelengths drawn through a sampling distribution |
| 2 | [Jakob and Hanika, 2019][upsampling] | Spectra from RGB colours, compact and energy-conserving |
| 2 | [Conty Estevez and Kulla, 2018][many-lights] | Choosing among many lights by their predicted contribution |
| 2 | [West and others, 2020][continuous-multiple-importance-sampling] | Continuous multiple importance sampling of wavelengths |
| 2 | [van de Ruit and Eisemann, 2021][spectral-sampling] | Spectral sampling guided by the light that arrives |

[abacus]: https://arxiv.org/abs/2110.11392
[afmm-gpu]: https://arxiv.org/abs/1205.4611
[agama-tori]: https://arxiv.org/abs/2512.06512
[arepo]: https://arxiv.org/abs/1909.04667
[atmosphere-rendering]: https://diglib.eg.org/handle/10.1111/cgf14050
[axelsson]: https://doi.org/10.1111/cgf.13202
[baert]: https://www.forceflow.be/2013/10/07/morton-encodingdecoding-through-bit-interleaving-implementations/
[barnes-hut]: https://www.nature.com/articles/324446a0
[bedorf-2014]: https://arxiv.org/abs/1409.5474
[bedorf]: https://arxiv.org/abs/1106.1900
[bennett-1982]: https://doi.org/10.1017/S0373463300022037
[binney-vasiliev-2023]: https://arxiv.org/abs/2206.03523
[bland-hawthorn-gerhard]: https://arxiv.org/abs/1602.07702
[bridge]: https://arxiv.org/abs/0706.2059
[ciddor]: https://doi.org/10.1364/AO.35.001566
[cie-fits]: https://research.nvidia.com/labs/rtr/publication/wyman2013simple/
[climate-2021]: https://arxiv.org/abs/2104.15076
[climate-2022]: https://arxiv.org/abs/2207.14598
[connolly]: https://doi.org/10.1137/20M1334796
[continuous-multiple-importance-sampling]: https://cs.uwaterloo.ca/~thachisu/cmis.pdf
[croci-giles]: https://arxiv.org/abs/2010.16225
[crumey-2014]: https://arxiv.org/abs/1405.4209
[css-color-4]: https://www.w3.org/TR/css-color-4/
[davis-bigelow]: https://www.rand.org/pubs/monograph_reports/MR1004.html
[dehnen-2000]: https://arxiv.org/html/astro-ph/0003209
[dehnen-2002]: https://arxiv.org/abs/astro-ph/0202512
[dehnen-2014]: https://arxiv.org/abs/1405.2255
[dust-extinction]: https://arxiv.org/abs/2304.01991
[eilers-2019]: https://arxiv.org/abs/1810.09466
[enzo-n]: https://arxiv.org/abs/2408.03128
[estimating-actions]: https://arxiv.org/abs/1511.08213
[farr-bertschinger]: https://doi.org/10.1086/518641
[fmm]: https://doi.org/10.1016/0021-9991(87)90140-9
[frost]: https://arxiv.org/abs/2011.14984
[fu-hanson]: https://doi.org/10.1109/tvcg.2007.2
[gadget-4]: https://arxiv.org/abs/2010.03567
[gadget-4-integer]: https://wwwmpa.mpa-garching.mpg.de/gadget4/doxygen/intposconvert_8h.html
[gaia-nearby-stars]: https://doi.org/10.1051/0004-6361/202039498
[genga-consumer]: https://arxiv.org/abs/2309.08217
[goldberg]: https://docs.oracle.com/cd/E19957-01/806-3568/ncg_goldberg.html
[gpu-driven]: https://advances.realtimerendering.com/s2015/aaltonenhaar_siggraph2015_combined_final_footer_220dpi.pdf
[grazier]: https://www.math.auckland.ac.nz/Research/Reports/Series/525.pdf
[greem]: https://arxiv.org/abs/0910.0121
[hairer]: https://doi.org/10.1017/S0962492902000144
[hernandez-bertschinger]: https://arxiv.org/abs/1708.07266
[hernandez-dehnen]: https://arxiv.org/abs/2401.07113
[hero-wavelength]: https://cgg.mff.cuni.cz/~wilkie/Website/EGSR_14.html
[hhs-2017]: https://arxiv.org/abs/1712.10116
[hhs-2020]: https://arxiv.org/abs/2009.06133
[hopkins]: https://doi.org/10.1098/rsta.2019.0052
[horowitz]: https://pages.cs.wisc.edu/~markhill/restricted/isscc2014_horowitz_power_scaling.pdf
[ias15]: https://arxiv.org/abs/1409.4779
[jz-fmm]: https://arxiv.org/abs/2609.09307
[makino-2006]: https://arxiv.org/abs/astro-ph/0604371
[many-lights]: https://fpsunflower.github.io/ckulla/data/many-lights-hpg2018.pdf
[md-energy]: https://pubs.aip.org/aip/jcp/article/136/22/224106/190814/Energy-conservation-in-molecular-dynamics
[mikaitis]: https://arxiv.org/abs/2001.01501
[mixed-cfd]: https://arxiv.org/abs/2608.24348
[o2gf]: https://arxiv.org/abs/1401.3600
[p3t]: https://arxiv.org/abs/1101.5504
[pbrt-spectra]: https://www.pbr-book.org/4ed/Radiometry,_Spectra,_and_Color/Representing_Spectral_Distributions
[pelupessy]: https://arxiv.org/abs/1205.5668
[perf-build]: https://nnethercote.github.io/perf-book/build-configuration.html
[pexo]: https://arxiv.org/abs/1910.01750
[pkdgrav3]: https://arxiv.org/abs/1609.08621
[quinn]: https://arxiv.org/abs/astro-ph/9710043
[random123]: https://users.cs.utah.edu/~hari/teaching/bigdata/random123sc11.pdf
[reproblas]: https://www2.eecs.berkeley.edu/Pubs/TechRpts/2015/EECS-2015-229.html
[reversible-2023]: https://arxiv.org/abs/2212.09745
[rfc-8878]: https://www.rfc-editor.org/rfc/rfc8878
[saha-tremaine]: https://arxiv.org/abs/astro-ph/9403057
[skirt]: https://arxiv.org/abs/2003.00721
[spectral-sampling]: https://doi.org/10.1111/cgf.14408
[spectral-tracking]: https://disneyanimation.com/publications/spectral-and-decomposition-tracking-for-rendering-heterogeneous-volumes
[sph-relative]: https://www.osti.gov/pages/servlets/purl/2283916
[splitmix]: https://doi.org/10.1145/2714064.2660195
[stagnation]: https://arxiv.org/abs/2610.10819
[survey]: https://arxiv.org/abs/2412.19322
[tpic]: https://arxiv.org/abs/2611.09624
[treecode2]: https://academic.oup.com/mnras/article/547/1/stag272/8475338
[upsampling]: https://rgl.epfl.ch/publications/Jakob2019Spectral
[yokota-barba]: https://arxiv.org/html/1108.5815
