use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthWarningScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "HealthWarningScenesTransitionSetupData", feature = "HealthWarningScenesTransitionSetupData")]
    class HealthWarningScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        methods {
            inst fn Init(healthWarningSceneSetupData: __il::Gc<crate::GlobalNamespace::HealthWarningSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
