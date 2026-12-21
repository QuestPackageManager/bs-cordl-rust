use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HealthWarningScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "HealthWarningScenesTransitionSetupDataSO", feature = "HealthWarningScenesTransitionSetupDataSO")]
    class HealthWarningScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        methods {
            inst fn Init(healthWarningSceneSetupData: __il::Gc<crate::GlobalNamespace::HealthWarningSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
