use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_DynamicScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "DynamicScenesTransitionSetupDataSO", feature = "DynamicScenesTransitionSetupDataSO")]
    class DynamicScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        methods {
            ctor fn New();
            inst fn SetScenes(scenes: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, sceneSetupData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SceneSetupData>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
