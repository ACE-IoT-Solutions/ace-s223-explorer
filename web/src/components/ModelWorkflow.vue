<template>
  <figure class="model-workflow" aria-labelledby="model-workflow-title">
    <figcaption id="model-workflow-title">How the portal uses your model</figcaption>
    <ol class="model-flow">
      <li>
        <div class="flow-stage">
          <h2>Author the model</h2>
          <p>Equipment, ports, connections, properties and control bindings.</p>
        </div>
        <div class="flow-connector"><span>Compile to RDF</span><svg viewBox="0 0 16 28" preserveAspectRatio="none" aria-hidden="true"><path d="M8 0v28m-5-5 5 5 5-5" /></svg></div>
      </li>
      <li>
        <div class="flow-stage graph-stage">
          <h2>S223 graph</h2>
          <p>Check constraints and infer additional relationships.</p>
        </div>
        <div class="flow-connector"><span>Generate from the graph</span><svg viewBox="0 0 16 28" preserveAspectRatio="none" aria-hidden="true"><path d="M8 0v28m-5-5 5 5 5-5" /></svg></div>
      </li>
      <li>
        <div class="flow-stage">
          <h2>Generated outputs</h2>
          <p>Brick views, graphics, fault rules and control exports.</p>
        </div>
      </li>
    </ol>
    <p class="simulation-inputs">Simulation combines the supported model with your flow and thermal inputs.</p>
  </figure>
</template>

<style scoped>
.model-workflow { margin:0; min-width:0; padding:1.5rem; border:1px solid var(--ace-border); border-radius:var(--ace-radius-lg); background:var(--ace-bg-elevated); box-shadow:var(--ace-shadow); }
figcaption { margin-bottom:1rem; color:var(--ace-text-muted); font:600 .875rem var(--ace-font-heading); }
.model-flow { margin:0; padding:0; list-style:none; }
.model-flow li { min-width:0; }
.flow-stage { padding:1rem 1.125rem; border:1px solid var(--ace-border-strong); border-radius:var(--ace-radius-md); background:var(--ace-bg); }
.flow-stage h2 { margin:0 0 .4rem; color:var(--ace-secondary); font-size:1rem; }
.flow-stage p { margin:0; color:var(--ace-text-muted); font-size:.875rem; line-height:1.5; }
.graph-stage { border-color:var(--ace-primary); }
.flow-connector { position:relative; height:3rem; display:flex; justify-content:center; }
.flow-connector svg { width:1rem; height:100%; fill:none; stroke:var(--ace-primary); stroke-width:1.5; }
.flow-connector span { position:absolute; left:calc(50% + .9rem); top:50%; transform:translateY(-50%); max-width:calc(50% - 1rem); color:var(--ace-text-muted); font-size:.875rem; line-height:1.25; }
.simulation-inputs { margin:1rem 0 0; color:var(--ace-text-muted); font-size:.875rem; line-height:1.5; }
@media(max-width:440px) { .model-workflow { padding:1rem; } .flow-connector { height:3.5rem; } }
</style>
