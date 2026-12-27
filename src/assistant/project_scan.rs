//! Read-only project inventory for PiStudio's AI project-understanding layer.
//!
//! This deliberately reports structural facts only. It does not mutate the
//! DataModel, read script source, execute Luau, or infer that a project is broken.
//! Expensive/deep follow-up analysis can use the stable instance paths returned
//! here and the existing paginated Explorer tree API.

use std::collections::BTreeMap;

use rbx_dom_weak::types::Ref;
use rustudio_core::doc::{is_a, Document};
use serde::{Deserialize, Serialize};

use crate::mcp::tree;

/// Bounded, deterministic inventory of the open DataModel.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProjectScanSummary {
    pub total_instances: usize,
    pub service_names: Vec<String>,
    pub class_counts: BTreeMap<String, usize>,
    pub script_count: usize,
    pub script_paths: Vec<String>,
    pub remote_count: usize,
    pub ui_root_count: usize,
    pub asset_instance_count: usize,
    /// Number of extra siblings sharing a name with an earlier sibling.
    pub duplicate_sibling_name_count: usize,
    /// True when more script paths existed than the requested detail limit.
    pub script_paths_truncated: bool,
}

/// Inventory the current place without modifying it.
///
/// `max_script_paths` bounds the returned detail list. The scan still counts
/// every script and instance so the summary remains accurate for large places.
pub fn scan_document(doc: &Document, max_script_paths: usize) -> ProjectScanSummary {
    let root = doc.dom.root_ref();
    let mut result = ProjectScanSummary::default();

    if let Some(data_model) = doc.dom.get_by_ref(root) {
        result.service_names = data_model
            .children()
            .iter()
            .filter_map(|r| doc.dom.get_by_ref(*r))
            .map(|i| i.name.to_string())
            .collect();
    }

    let mut stack: Vec<Ref> = doc
        .dom
        .get_by_ref(root)
        .map(|i| i.children().iter().rev().copied().collect())
        .unwrap_or_default();

    while let Some(r) = stack.pop() {
        let Some(instance) = doc.dom.get_by_ref(r) else {
            continue;
        };

        result.total_instances += 1;
        *result.class_counts.entry(instance.class.as_str().to_owned()).or_insert(0) += 1;

        if is_a(instance.class.as_str(), "LuaSourceContainer") {
            result.script_count += 1;
            if result.script_paths.len() < max_script_paths {
                result.script_paths.push(tree::path(doc, r));
            } else {
                result.script_paths_truncated = true;
            }
        }

        if matches!(
            instance.class.as_str(),
            "RemoteEvent" | "UnreliableRemoteEvent" | "RemoteFunction"
                | "BindableEvent" | "BindableFunction"
        ) {
            result.remote_count += 1;
        }

        if matches!(
            instance.class.as_str(),
            "ScreenGui" | "SurfaceGui" | "BillboardGui"
        ) {
            result.ui_root_count += 1;
        }

        if matches!(
            instance.class.as_str(),
            "Decal" | "Texture" | "MeshPart" | "SpecialMesh"
                | "Sound" | "Animation"
        ) {
            result.asset_instance_count += 1;
        }

        let mut sibling_names = std::collections::HashSet::new();
        for child in instance.children() {
            if let Some(child_instance) = doc.dom.get_by_ref(*child) {
                if !sibling_names.insert(child_instance.name.as_str()) {
                    result.duplicate_sibling_name_count += 1;
                }
            }
            stack.push(*child);
        }
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use rbx_dom_weak::InstanceBuilder;

    #[test]
    fn scans_project_structure_without_mutating_it() {
        let mut doc = Document::empty();
        doc.ensure_services();
        let workspace = doc.workspace().unwrap();
        let model = doc.dom.insert(workspace, InstanceBuilder::new("Model").with_name("World"));
        doc.dom.insert(model, InstanceBuilder::new("Script").with_name("Controller"));
        doc.dom.insert(model, InstanceBuilder::new("RemoteEvent").with_name("Attack"));
        doc.dom.insert(model, InstanceBuilder::new("ScreenGui").with_name("HUD"));
        doc.dom.insert(model, InstanceBuilder::new("Part").with_name("Wall"));
        doc.dom.insert(model, InstanceBuilder::new("Part").with_name("Wall"));

        let before = doc.dom.get_by_ref(model).unwrap().children().len();
        let summary = scan_document(&doc, 1);

        assert!(summary.total_instances >= 6);
        assert!(summary.service_names.iter().any(|name| name == "Workspace"));
        assert_eq!(summary.script_count, 1);
        assert_eq!(summary.script_paths.len(), 1);
        assert_eq!(summary.script_paths[0], "Workspace.World.Controller");
        assert_eq!(summary.remote_count, 1);
        assert_eq!(summary.ui_root_count, 1);
        assert_eq!(summary.duplicate_sibling_name_count, 1);
        assert_eq!(doc.dom.get_by_ref(model).unwrap().children().len(), before);
        assert!(!summary.script_paths_truncated);
    }

    #[test]
    fn script_detail_limit_does_not_change_total_count() {
        let mut doc = Document::empty();
        doc.ensure_services();
        let workspace = doc.workspace().unwrap();
        let model = doc.dom.insert(workspace, InstanceBuilder::new("Model").with_name("World"));
        for n in 0..4 {
            doc.dom.insert(model, InstanceBuilder::new("Script").with_name(format!("Script{n}")));
        }

        let summary = scan_document(&doc, 2);
        assert_eq!(summary.script_count, 4);
        assert_eq!(summary.script_paths.len(), 2);
        assert!(summary.script_paths_truncated);
    }
}
