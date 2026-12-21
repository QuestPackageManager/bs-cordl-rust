use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShaderWarmupScenesTransitionSetupDataSO")]
cordl_type! {
    #[il2cpp("", "ShaderWarmupScenesTransitionSetupDataSO", feature = "ShaderWarmupScenesTransitionSetupDataSO")]
    class ShaderWarmupScenesTransitionSetupDataSO: crate::GlobalNamespace::ScenesTransitionSetupDataSO {
        methods {
            inst fn Init(shaderWarmupSceneSetupData: __il::Gc<crate::GlobalNamespace::ShaderWarmupSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
