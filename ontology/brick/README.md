# Brick source pins and projection witness

The local Brick 1.5.0 ontology and alignment files are pinned in `manifest.json` by
SHA-256. The full `Brick-1.5.0.ttl` includes the REC classes and compatibility
patches from Brick's REC submodule commit `c3984ed78232165226a8764567adc4223eddcb2f`;
the Brick source commit is `3fdb57060a520d333910eb3902eb02ac25c5cf86`.
`Brick-only-1.5.0.ttl` is the official release asset described below. The
workspace's `ontology/223p.ttl` is the pinned S223 vocabulary used for source
class checks.

Run `.venv/bin/python scripts/check-brick-sources.py` to verify the manifest
hashes, declared class targets and source classes in the projection and preset
data, ancestry witnesses, supported authoring templates, and literal Point
classes selected in `crates/brick-view/src/points.rs`. This is a source witness;
it does not establish output graph correctness or Brick shape conformance.

The upstream Brick alignment is retained as evidence, not treated as a complete
mapping specification. The code follows its Coil → `brick:Coil` and
ActuatableProperty → Command guidance, while interpreting observable properties
as Sensors and using property quantity, medium, and role to select more specific
Point classes. `Setpoint` is not an S223 class in the pinned vocabulary:
setpoint intent comes from the incoming `s223:hasSetpoint` relation.

The prior README's URL and checksum refer specifically to the Brick-only
release asset: `https://github.com/BrickSchema/Brick/releases/download/v1.5.0/Brick-only.ttl`
(SHA-256 `6bf1a0c8526eacd807173243bcb8b3e37c368083aaa98f9f831a5b2da4bebb42`).
The release listing is at https://brickschema.org/resources/ and format guidance
at https://docs.brickschema.org/lifecycle/distribution.html.
