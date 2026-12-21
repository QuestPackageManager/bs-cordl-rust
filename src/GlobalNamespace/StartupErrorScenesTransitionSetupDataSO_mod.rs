use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartupErrorScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "StartupErrorScenesTransitionSetupDataSO", feature = "StartupErrorScenesTransitionSetupDataSO")]
    class StartupErrorScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        methods {
            inst fn Init(startupErrorSceneSetupData: __il::Gc<crate::GlobalNamespace::StartupErrorSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
