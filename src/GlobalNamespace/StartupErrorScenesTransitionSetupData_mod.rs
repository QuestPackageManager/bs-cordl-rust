use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StartupErrorScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "StartupErrorScenesTransitionSetupData", feature = "StartupErrorScenesTransitionSetupData")]
    class StartupErrorScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        methods {
            inst fn Init(startupErrorSceneSetupData: __il::Gc<crate::GlobalNamespace::StartupErrorSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
