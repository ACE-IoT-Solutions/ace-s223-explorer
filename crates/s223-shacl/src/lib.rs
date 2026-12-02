//! Focused SHACL validation and inference for ASHRAE 223.
#![deny(missing_docs)]

/// SHACL feasibility and coverage status. This is intentionally explicit: unsupported shapes do not
/// silently produce a successful validation result.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Coverage {
    /// Shape constraint feature identifiers implemented by this build.
    pub supported: Vec<&'static str>,
    /// Shape constraint feature identifiers not implemented by this build.
    pub unsupported: Vec<&'static str>,
}

/// Returns the current honest coverage statement for the spike.
pub fn coverage() -> Coverage {
    Coverage {
        supported: vec![],
        unsupported: vec![
            "sh:targetClass",
            "sh:targetNode",
            "sh:targetSubjectsOf",
            "sh:targetObjectsOf",
            "sh:property",
            "sh:path",
            "sh:minCount",
            "sh:maxCount",
            "sh:datatype",
            "sh:class",
            "sh:nodeKind",
            "sh:SPARQLConstraint",
            "sh:SPARQLRule",
            "sh:TripleRule",
            "sh:or",
            "sh:and",
            "sh:not",
            "sh:qualifiedValueShape",
            "sh:closed",
            "sh:pattern",
            "sh:in",
            "sh:hasValue",
            "sh:uniqueLang",
            "sh:languageIn",
            "sh:lessThan",
            "sh:lessThanOrEquals",
        ],
    }
}
