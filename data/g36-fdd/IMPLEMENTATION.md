# AHU analytics source scope

The native implementation in `crates/s223-fdd/src/guideline36` follows the
multi-zone AHU equations, SI uncertainty defaults, applicability tables and timing
in ASHRAE Guideline 36-2021, Addendum p, approved February 29, 2024:

https://www.ashrae.org/file%20library/technical%20resources/standards%20and%20guidelines/standards%20addenda/g36_2021_p_20240229.pdf

This source is distinct from the Buildings control sequences' recorded edition.
Its 15 AHU condition numbers are also distinct from NIST APAR's 28 rule numbers.
Neither family substitutes for the other. They bind the same original S223
Properties wherever the physical channels overlap.

The pinned MIT open-fdd files in this directory are a separately attributed
historical implementation of G36-2018 FC1–13. They are not the native execution
engine, and their numerical constants or implementation discrepancies do not
override the published Addendum p equations.

All numerical calculations use SI units. Missing channels, ambiguity, incompatible
units, discontinuities and insufficient history yield unknown evidence. Actual
source-associated zone-group mode Properties drive ModeDelay; AHU valve/damper
operating-state changes are counted separately for FC4. Test mode has an explicit
start timestamp and expires after at most 120 minutes.

The first supported state table is the common outdoor/economizer damper topology.
Return-fan or multiple-outdoor-damper topologies report a named configuration
prerequisite until their distinct damper command is identified; they are never
silently evaluated with the common-damper state table. Absent coils make their
inactive-coil tests inapplicable. Present coils without dedicated entering/leaving
measurements report missing evidence for FC14/15. Fan correction factors are
signed, explicit context for actual sensor positions: FC14 subtracts fan heat
from the threshold if the downstream measurement includes the fan; a dedicated
coil sensor pair uses zero.

The minimum outdoor fraction for FC6 must be actual active minimum outdoor flow
divided by actual total supply flow (or a directly bound equivalent signal).
The APAR model's static minimum-outdoor design fraction is not silently reused as
that varying measured quantity.

Behavioral verification and the independent normative-source review are recorded
under `verification/fifth-pass/g36/`. No ASHRAE certification or complete AHU
configuration coverage is claimed.
