use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ShaderWarmupScenesTransitionSetupData")]
cordl_type! {
    #[il2cpp("", "ShaderWarmupScenesTransitionSetupData", feature = "ShaderWarmupScenesTransitionSetupData")]
    class ShaderWarmupScenesTransitionSetupData: crate::GlobalNamespace::ScenesTransitionSetupData {
        methods {
            inst fn Init(shaderWarmupSceneSetupData: __il::Gc<crate::GlobalNamespace::ShaderWarmupSceneSetupData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
