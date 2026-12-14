# Native symbol review: targeted B13 remediation

The initial label-blind review failed to identify the circle/cross Junction,
mistook DomainSpace for an air grille, and could not determine cooling service
or the specific liquid. These changes address the native glyph gaps; they do
not replace that failed review or establish B13 acceptance.

- Junction is a continuous connector with a filled dot, without an enclosing
  instrument-like ring. Its authored identity remains Junction.
- DomainSpace and PhysicalSpace share an abstract wireframe air-volume
  pictogram with airflow cues. It describes a served volume, not literal
  architectural geometry; callers retain their distinct graph class metadata.
- CoolingCoil retains coil geometry and gains a separate six-arm snowflake.
  This is an explicit portal cooling-service pictogram, not an assertion that
  this composite glyph is a standardized engineering symbol. The generic and
  heating coils do not receive a cooling cue.

The modified paths stay within the existing 48 by 32 local glyph coordinates:
Junction x=0..48/y=13..19; CoolingCoil x=0..48/y=0..32; air-volume
x=1..47/y=1..31. Stroke width is applied by the caller as before.

## Published notation and limits

[ASHRAE Fundamentals 2025, chapter 39, Table 7](https://handbook.ashrae.org/handbooks/F25/SI/F25_Ch39/F25_Ch39_si.aspx)
provides HVAC drawing symbols as guidance, explaining that the underlying
ANSI/ASHRAE 134-2005 (RA 2014) was withdrawn in February 2018. It includes
CHWS/CHWR pipe identification and separate heating/cooling coil symbols.
Its [cooling-coil graphic](https://handbook.ashrae.org/handbooks/F25/SI/F25_Ch39/figures/cooling_coil.jpg)
uses a minus inside a circle between side rails. The prior portal zigzag
overlapped its tiny minus; the remediation uses a larger separated pictogram
to support label-blind recognition. The wireframe served volume is likewise
a portal convention, not a copied ASHRAE symbol.

Air/water medium and cooling-service line cues belong to the scene renderer,
where actual medium IRIs and service semantics are available. A generic coil
or blue line alone does not establish water or chilled-water service.
No actuator entity, VAV control law, or new process equipment is implied by
these glyph changes. A fresh independent blind review remains necessary.
