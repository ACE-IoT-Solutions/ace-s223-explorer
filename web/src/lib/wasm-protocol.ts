/** Mechanical worker protocol: operation names mirror actual exported Rust entry points. */
export const operations = [
  'retain_dataset', 'release_dataset', 'invoke_retained_dataset',
  'lineage', 'workspace_manifests', 'generate_workspace_layer', 'generate_workspace_layers', 'generate_workspace_stages', 'guideline36_source_diagram', 'guideline36_from_graph', 'inspect_guideline36', 'generate_guideline36', 'detach_guideline36', 'default_layer_context', 'layer_model_values', 'format_rdf', 'simulation_inputs', 'capabilities', 'compile_project', 'migrate_project', 'validate_project', 'validate_turtle',
  'equipment_catalog', 'control_catalog', 'import_turtle', 'generate_artifacts',
  'evaluate_apar_from_graph', 'evaluate_fdd', 'evaluate_apar', 'apar_catalog', 'simulate_project', 'generate_from_graph', 'simulate_from_graph',
  'brick_diagram', 'render_operator', 'simulate_controls_project', 'simulate_controls_from_graph',
  'editor_copy', 'editor_catalog', 'editor_state', 'editor_operation', 'export_brick', 'editor_sensor_recipes', 'engine_entrypoints',
] as const;
export type Operation = typeof operations[number];
