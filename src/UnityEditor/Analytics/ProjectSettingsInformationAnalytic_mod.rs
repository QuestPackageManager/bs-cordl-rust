use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+Analytics+ProjectSettingsInformationAnalytic")]
cordl_type! {
    #[il2cpp("UnityEditor.Analytics", "ProjectSettingsInformationAnalytic", feature = "UnityEditor+Analytics+ProjectSettingsInformationAnalytic")]
    class ProjectSettingsInformationAnalytic: crate::UnityEngine::Analytics::AnalyticsEventBase, fields_at = 0x2c {
        fields {
            pub agent_types_count: i32,
            pub areas_count: i32,
        }
        methods {
            static fn CreateProjectSettingsInformationAnalytic() -> __il::Gc<crate::UnityEditor::Analytics::ProjectSettingsInformationAnalytic>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
