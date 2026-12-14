use super::*;
impl Reader<'_> {
    pub(super) fn nodes(&mut self, hints: Option<&ProjectDocument>) -> Result<(), Vec<Diagnostic>> {
        let catalog = s223_model::equipment_catalog();
        let classes = catalog
            .iter()
            .map(|t| format!("<{NS}{}>", t.s223_class))
            .collect::<BTreeSet<_>>()
            .into_iter()
            .collect::<Vec<_>>()
            .join(" ");
        let mut selected = BTreeMap::<String, s223_model::EquipmentTemplate>::new();
        for row in rows(self.graph, &format!("SELECT DISTINCT ?s ?class WHERE {{ VALUES ?class {{ {classes} }} ?s a/<http://www.w3.org/2000/01/rdf-schema#subClassOf>* ?class }}"))? {
            let (Some(subject),Some(class))=(&row[0],&row[1]) else {continue};
            let subject=term(subject);let class=term(class);let local=class.strip_prefix(NS).unwrap_or(&class);
            let Some(template)=catalog.iter().find(|t| t.s223_class==local) else {continue};
            if selected.get(&subject).is_none_or(|previous| s223_model::class_priority(&previous.s223_class)<s223_model::class_priority(local)) {selected.insert(subject,template.clone());}
        }
        for subject in subjects(self.graph, "Equipment")? {
            if !selected.contains_key(&subject) {
                self.issue(
                    "UnrepresentedEquipmentClass",
                    "Pinned Equipment is outside the authoring catalog; its RDF remains retained",
                    &subject,
                );
            }
        }
        for (index, (subject, template)) in selected.iter().enumerate() {
            let id = self.assign(subject, format!("equipment-{}", index + 1));
            let layout = hints
                .and_then(|h| h.equipment.iter().find(|e| e.id == id))
                .map(|e| e.layout.clone())
                .unwrap_or(Point {
                    x: 80.0 + (index % 4) as f64 * 280.0,
                    y: 100.0 + (index / 4) as f64 * 200.0,
                });
            self.project.equipment.push(Equipment {
                physical_location: None,
                roles: Some(self.index.values(subject, &format!("{NS}hasRole"))?),
                brick_class_iri: None,
                id,
                template: template.id.clone(),
                name: self
                    .index
                    .one(subject, LABEL)
                    .unwrap_or_else(|| template.s223_class.clone()),
                contained_in: None,
                domain: self
                    .index
                    .one(subject, &format!("{NS}hasDomain"))
                    .map(|s| s.strip_prefix(NS).unwrap_or(&s).to_owned()),
                actuates: None,
                layout,
                brick_container: None,
                ports: vec![],
            });
        }
        for (subject, template) in &selected {
            let owner = self.key(subject).unwrap();
            let mut ports = self
                .index
                .values(subject, &format!("{NS}hasConnectionPoint"))?;
            // cnx is the authorable symmetric link. Read its typed endpoint
            // directly as well as the fully inferred hasConnectionPoint form.
            let linked=rows(self.graph,&format!("SELECT ?cp WHERE {{ {{ <{subject}> <{NS}cnx> ?cp }} UNION {{ ?cp <{NS}cnx> <{subject}> }} }}"))?;
            ports.extend(
                linked
                    .into_iter()
                    .filter_map(|r| r[0].as_ref().map(term))
                    .filter(|r| is_a(self.graph, r, "ConnectionPoint")),
            );
            ports.sort();
            ports.dedup();
            for (index, cp) in ports.iter().enumerate() {
                let prefix = format!("urn:pid:{}:port:{owner}:", self.project.project.id);
                let mut local = cp
                    .strip_prefix(&prefix)
                    .filter(|p| valid_id(p))
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("port-{}", index + 1));
                let mut suffix = 1;
                while self
                    .project
                    .equipment
                    .iter()
                    .find(|e| e.id == owner)
                    .unwrap()
                    .ports
                    .iter()
                    .any(|p| p.id == local)
                {
                    local = format!("port-{}-{suffix}", index + 1);
                    suffix += 1;
                }
                let role = if is_a(self.graph, cp, "InletConnectionPoint") {
                    "inlet"
                } else if is_a(self.graph, cp, "OutletConnectionPoint") {
                    "outlet"
                } else {
                    "bidirectional"
                };
                let medium_iri = self
                    .index
                    .one(cp, &format!("{NS}hasMedium"))
                    .unwrap_or_default();
                let medium = match medium_iri.strip_prefix(NS).unwrap_or(&medium_iri) {
                    "Fluid-Air" => "air",
                    "Fluid-Water" => "water",
                    "Water-ChilledWater" => "chilled-water",
                    "Water-HotWater" => "hot-water",
                    "Constituent-Electricity" => "electricity",
                    "Mix-Fluid" => "mix-fluid",
                    _ => "unsupported-medium",
                };
                if medium == "unsupported-medium" {
                    self.issue(
                        "UnsupportedGraphMedium",
                        "No physical solver is implemented for this authored medium",
                        cp,
                    );
                }
                let key = format!("{owner}:{local}");
                self.ids.insert(cp.clone(), key.clone());
                self.mapping
                    .insert(cp.clone(), resource_iri(&self.project, &key));
                let semantic_role = self
                    .index
                    .values(cp, &format!("{NS}hasRole"))?
                    .into_iter()
                    .find(|s| s.starts_with(NS))
                    .map(|s| s[NS.len()..].to_owned());
                self.project
                    .equipment
                    .iter_mut()
                    .find(|e| e.id == owner)
                    .unwrap()
                    .ports
                    .push(Port {
                        is_optional: None,
                        paired_with: None,
                        id: local,
                        medium: medium.into(),
                        role: role.into(),
                        boundary_role: None,
                        semantic_role,
                        is_boundary: None,
                        maps_to: None,
                    });
            }
            if template.sensor && ports.len() > 1 {
                self.issue(
                    "SensorPorts",
                    "Sensor has explicit ports; they remain in the graph",
                    subject,
                );
            }
        }
        for subject in selected.keys() {
            let id = self.key(subject).unwrap();
            let parents = rows(
                self.graph,
                &format!(
                    "SELECT ?parent WHERE {{ ?parent <{NS}contains> {} }}",
                    resource_term(subject)
                ),
            )?;
            let parent = parents
                .into_iter()
                .filter_map(|r| r[0].as_ref().and_then(|v| self.key(&term(v))))
                .find(|id| self.project.equipment.iter().any(|e| e.id == *id));
            let target = self
                .index
                .one(subject, &format!("{NS}actuates"))
                .and_then(|v| self.key(&v));
            let equipment = self
                .project
                .equipment
                .iter_mut()
                .find(|e| e.id == id)
                .unwrap();
            equipment.contained_in = parent;
            equipment.actuates = target;
        }
        let mappings: Vec<_> = self
            .ids
            .iter()
            .filter(|(_, key)| key.contains(':'))
            .map(|(resource, key)| (resource.clone(), key.clone()))
            .collect();
        for (resource, key) in mappings {
            let target = self
                .index
                .one(&resource, &format!("{NS}mapsTo"))
                .and_then(|r| self.key(&r))
                .and_then(|key| endpoint(&key));
            let cp = endpoint(&key).unwrap();
            let paired = self
                .index
                .one(&resource, &format!("{NS}pairedConnectionPoint"))
                .and_then(|r| self.key(&r))
                .and_then(|key| endpoint(&key))
                .filter(|e| e.equipment == cp.equipment)
                .map(|e| e.port);
            let optional = matches!(
                self.graph.query(&format!(
                    "ASK {{ ?owner <{NS}hasOptionalConnectionPoint> <{resource}> }}"
                )),
                Ok(QueryResults::Boolean(true))
            );
            let port = self
                .project
                .equipment
                .iter_mut()
                .find(|e| e.id == cp.equipment)
                .unwrap()
                .ports
                .iter_mut()
                .find(|p| p.id == cp.port)
                .unwrap();
            port.maps_to = target;
            port.paired_with = paired;
            port.is_optional = optional.then_some(true);
            let root = format!("urn:pid:{}:system", self.project.project.id);
            port.is_boundary = matches!(
                self.graph.query(&format!(
                    "ASK {{ <{root}> <{NS}hasBoundaryConnectionPoint> <{resource}> }}"
                )),
                Ok(QueryResults::Boolean(true))
            )
            .then_some(true);
        }
        for (index, subject) in subjects(self.graph, "Connection")?.into_iter().enumerate() {
            let id = self.assign(&subject, format!("connection-{}", index + 1));
            let mut points = self.index.values(&subject, &format!("{NS}connectsAt"))?;
            points.extend(
                rows(
                    self.graph,
                    &format!("SELECT ?cp WHERE {{ ?cp <{NS}connectsThrough> <{subject}> }}"),
                )?
                .into_iter()
                .filter_map(|r| r[0].as_ref().map(term)),
            );
            points.extend(rows(self.graph,&format!("SELECT ?cp WHERE {{ {{ <{subject}> <{NS}cnx> ?cp }} UNION {{ ?cp <{NS}cnx> <{subject}> }} }}"))?.into_iter().filter_map(|r|r[0].as_ref().map(term)).filter(|r|is_a(self.graph,r,"ConnectionPoint")));
            points.sort();
            points.dedup();
            let mut endpoints: Vec<_> = points
                .iter()
                .filter_map(|cp| self.key(cp).and_then(|key| endpoint(&key)))
                .collect();
            if endpoints.len() > 2 {
                self.issue("BranchedGraphConnection","All ConnectionPoint branches are editable; physical simulation requires an explicit junction model",&subject);
            }
            if endpoints.len() < 2 {
                self.issue("UnrepresentedConnectionEndpoints","Connection has fewer than two supported endpoints; all its RDF assertions remain retained",&subject);
                continue;
            }
            endpoints.sort_by_key(|ep| {
                self.project
                    .equipment
                    .iter()
                    .find(|e| e.id == ep.equipment)
                    .and_then(|e| e.ports.iter().find(|p| p.id == ep.port))
                    .map(|p| if p.role == "outlet" { 0 } else { 1 })
                    .unwrap_or(2)
            });
            let route = hints
                .and_then(|h| h.connections.iter().find(|c| c.id == id))
                .map(|c| c.route.clone())
                .unwrap_or_default();
            self.project.connections.push(Connection {
                branches: (endpoints.len() > 2).then(|| endpoints[2..].to_vec()),
                id,
                from: endpoints[0].clone(),
                to: endpoints[1].clone(),
                route,
            });
        }
        for (index, subject) in subjects(self.graph, "PhysicalSpace")?
            .into_iter()
            .enumerate()
        {
            let id = self.assign(&subject, format!("space-{}", index + 1));
            let spaces = self.index.values(&subject, &format!("{NS}encloses"))?;
            if spaces.len() > 1 {
                self.issue("MultipleEnclosedDomainSpaces","The graphic retains all enclosures; the legacy thermal room adapter supports one",&subject);
            }
            self.project.zones.push(Zone {
                id,
                name: self
                    .index
                    .one(&subject, LABEL)
                    .unwrap_or_else(|| "Physical space".into()),
                air_space: spaces.first().and_then(|r| self.key(r)),
                contained_in: None,
            });
        }
        let root = format!("urn:pid:{}:system", self.project.project.id);
        let authored_systems: Vec<_> = subjects(self.graph, "System")?
            .into_iter()
            .filter(|s| s != &root)
            .collect();
        for (index, subject) in authored_systems.iter().enumerate() {
            self.assign(subject, format!("system-{}", index + 1));
        }
        let mut systems = vec![];
        for subject in authored_systems {
            let members = self
                .index
                .values(&subject, &format!("{NS}hasMember"))?
                .iter()
                .filter_map(|r| self.key(r))
                .collect();
            let boundaries = self
                .index
                .values(&subject, &format!("{NS}hasBoundaryConnectionPoint"))?
                .iter()
                .filter_map(|r| self.key(r).and_then(|key| endpoint(&key)))
                .collect();
            systems.push(System {
                brick_class_iri: None,
                layout: None,
                id: self.key(&subject).unwrap(),
                name: self
                    .index
                    .one(&subject, LABEL)
                    .unwrap_or_else(|| "System".into()),
                members,
                boundary_connection_points: boundaries,
                assembly_equipment_id: None,
            });
        }
        if !systems.is_empty() {
            self.project.systems = Some(systems);
        }
        let mut zones = vec![];
        for (index, subject) in subjects(self.graph, "Zone")?.into_iter().enumerate() {
            let id = self.assign(&subject, format!("zone-{}", index + 1));
            zones.push(SemanticZone {
                brick_class_iri: None,
                layout: None,
                id,
                name: self
                    .index
                    .one(&subject, LABEL)
                    .unwrap_or_else(|| "Zone".into()),
                domain: self
                    .index
                    .one(&subject, &format!("{NS}hasDomain"))
                    .unwrap_or_default()
                    .trim_start_matches(NS)
                    .into(),
                domain_spaces: self
                    .index
                    .values(&subject, &format!("{NS}hasDomainSpace"))?
                    .iter()
                    .filter_map(|r| self.key(r))
                    .collect(),
            });
        }
        if !zones.is_empty() {
            self.project.semantic_zones = Some(zones);
        }
        Ok(())
    }
}
fn resource_term(resource: &str) -> String {
    if resource.starts_with("_:") {
        resource.into()
    } else {
        format!("<{resource}>")
    }
}
fn endpoint(key: &str) -> Option<Endpoint> {
    let (equipment, port) = key.split_once(':')?;
    Some(Endpoint {
        equipment: equipment.into(),
        port: port.into(),
    })
}
