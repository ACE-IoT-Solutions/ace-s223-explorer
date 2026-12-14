//! Recover standard Brick wrappers and explicit locations without embedded authoring JSON.
use super::*;
impl Reader<'_> {
    pub(super) fn brick_metadata(&mut self) -> Result<(), Vec<Diagnostic>> {
        for row in rows(
            self.graph,
            &format!(
                "SELECT ?equipment ?space WHERE {{ ?equipment <{NS}hasPhysicalLocation> ?space }}"
            ),
        )? {
            let (Some(e), Some(s)) = (&row[0], &row[1]) else {
                continue;
            };
            let (Some(e), Some(s)) = (self.key(&term(e)), self.key(&term(s))) else {
                continue;
            };
            if let Some(equipment) = self.project.equipment.iter_mut().find(|v| v.id == e) {
                equipment.physical_location = Some(s);
            }
        }
        let rows=rows(self.graph,&format!("SELECT DISTINCT ?source ?class WHERE {{ {{ ?source a <{APP_NS}BrickPresentationGroup>; <{APP_NS}brickClass> ?class }} UNION {{ ?source a ?class }} FILTER(isIRI(?source)) }}"))?;
        for row in rows {
            let (Some(source), Some(class)) = (&row[0], &row[1]) else {
                continue;
            };
            let source = term(source);
            let class = term(class);
            if self.key(&source).is_some() || !crate::brick_groups::brick_container_class(&class) {
                continue;
            }
            let mut members = self
                .index
                .values(&source, &format!("{APP_NS}hasPresentationMember"))?;
            if members.is_empty() {
                for predicate in [
                    "https://brickschema.org/schema/Brick#hasPart",
                    "https://brickschema.org/schema/Brick#hasPoint",
                    "https://w3id.org/rec#hasPart",
                    "https://w3id.org/rec#includes",
                ] {
                    members.extend(self.index.values(&source, predicate)?);
                }
            }
            if members.is_empty() {
                continue;
            }
            let id = self.assign(
                &source,
                format!(
                    "brick-group-{}",
                    self.project.brick_groups.iter().flatten().count() + 1
                ),
            );
            self.mapping.insert(
                source.clone(),
                crate::brick_groups::brick_group_iri(&self.project, &id),
            );
            self.project
                .brick_groups
                .get_or_insert_with(Vec::new)
                .push(BrickGroup {
                    id,
                    name: self
                        .index
                        .one(&source, LABEL)
                        .or_else(|| self.index.one(&source, &format!("{APP_NS}viewLabel")))
                        .unwrap_or_else(|| "Brick container".into()),
                    class_iri: class,
                    members,
                });
        }
        Ok(())
    }
}
