use serde::Serialize;

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
#[expect(dead_code)]
pub enum DataClassification {
    Public,
    Internal,
    Confidential,
    Restricted,
    Critical,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum ModuleStatus {
    Active,
    Reserved,
}

#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
pub struct ModuleDescriptor {
    pub id: &'static str,
    pub name: &'static str,
    pub ui_path: Option<&'static str>,
    pub status: ModuleStatus,
    pub classification: DataClassification,
    pub live: bool,
}

pub fn catalog() -> &'static [ModuleDescriptor] {
    &[
        ModuleDescriptor {
            id: "live-system-state",
            name: "Live System State",
            ui_path: Some("/command/state"),
            status: ModuleStatus::Active,
            classification: DataClassification::Internal,
            live: true,
        },
        ModuleDescriptor {
            id: "repository-monitor",
            name: "Repository Monitor",
            ui_path: Some("/command/repository"),
            status: ModuleStatus::Active,
            classification: DataClassification::Internal,
            live: true,
        },
        ModuleDescriptor {
            id: "resource-registry",
            name: "Digital Assets",
            ui_path: Some("/command/resources"),
            status: ModuleStatus::Active,
            classification: DataClassification::Internal,
            live: false,
        },
        ModuleDescriptor {
            id: "contracts-engagements",
            name: "Contracts & Engagements",
            ui_path: None,
            status: ModuleStatus::Reserved,
            classification: DataClassification::Confidential,
            live: false,
        },
        ModuleDescriptor {
            id: "finance",
            name: "Finance",
            ui_path: None,
            status: ModuleStatus::Reserved,
            classification: DataClassification::Restricted,
            live: true,
        },
        ModuleDescriptor {
            id: "intellectual-property",
            name: "Intellectual Property",
            ui_path: None,
            status: ModuleStatus::Reserved,
            classification: DataClassification::Restricted,
            live: false,
        },
        ModuleDescriptor {
            id: "mathematical-playground",
            name: "Mathematical Playground",
            ui_path: Some("/command/math-playground"),
            status: ModuleStatus::Active,
            classification: DataClassification::Internal,
            live: false,
        },
        ModuleDescriptor {
            id: "resolution-control",
            name: "Resolution Control (preview)",
            ui_path: None,
            status: ModuleStatus::Reserved,
            classification: DataClassification::Confidential,
            live: false,
        },
        ModuleDescriptor {
            id: "people",
            name: "People",
            ui_path: None,
            status: ModuleStatus::Reserved,
            classification: DataClassification::Restricted,
            live: false,
        },
    ]
}

pub fn catalog_with_resolution(available: bool) -> Vec<ModuleDescriptor> {
    catalog_with_features(available, false)
}

pub fn catalog_with_features(
    resolution_available: bool,
    ai_intake_available: bool,
) -> Vec<ModuleDescriptor> {
    let mut modules = catalog().to_vec();
    if ai_intake_available {
        modules.push(ModuleDescriptor {
            id: "ai-intake",
            name: "AI Intake",
            ui_path: Some("/command/ai-intake"),
            status: ModuleStatus::Active,
            classification: DataClassification::Confidential,
            live: true,
        });
    }
    if resolution_available {
        let module = modules
            .iter_mut()
            .find(|m| m.id == "resolution-control")
            .expect("declared module");
        module.status = ModuleStatus::Active;
        module.ui_path = Some("/command/resolution-control");
    }
    modules
}

#[cfg(test)]
mod tests {
    use super::{DataClassification, ModuleStatus, catalog};

    #[test]
    fn catalog_contains_only_declared_modules() {
        let modules = catalog();
        assert_eq!(modules.len(), 9);
        assert_eq!(modules[0].status, ModuleStatus::Active);
        assert_eq!(modules[1].classification, DataClassification::Internal);
        assert_eq!(modules[3].id, "contracts-engagements");
        assert_eq!(modules[3].status, ModuleStatus::Reserved);
        assert_eq!(modules[3].classification, DataClassification::Confidential);
    }
    #[test]
    fn resolution_preview_is_confidential_and_reserved_until_available() {
        for enabled in [false, true] {
            let modules = super::catalog_with_resolution(enabled);
            let module = modules
                .iter()
                .find(|m| m.id == "resolution-control")
                .unwrap();
            assert_eq!(module.classification, DataClassification::Confidential);
            assert_eq!(module.status == ModuleStatus::Active, enabled);
            assert_eq!(module.ui_path.is_some(), enabled);
        }
    }
}
