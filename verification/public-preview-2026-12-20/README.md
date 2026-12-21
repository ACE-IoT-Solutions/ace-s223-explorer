# December 20 local candidate acceptance

[Result and scope](result.json) identifies the current local module and native
binary. [Changed source identities](candidate-source-files.json) are relative to
the recorded base commit. Native tests, generated contracts, formatting and WASM
target checks are in [rust.log](rust.log); browser runs are retained separately
for [development](development-browser.log) and the real
[production base path](production-browser.log).

The current native executable was rebuilt and has a different byte identity from
the December 15 capture. Its twelve complete coupled results match the archived
outputs exactly; [the replay checker](replay-coupled-native.py) and
[result](native-coupled-replay.json) retain both binary identities. The current
WASM matches its captured identity and also passes twelve complete archive
comparisons. All 23 source files retained by that coupled capture still match.
These are replays, not new independent Modelica executions or wider physical
validation. Original captures and their dates remain unchanged.

Linux benchmark CI and exact hosted acceptance are separate pending steps.
The local receiver-fixture skip establishes no new live workbook delivery.
