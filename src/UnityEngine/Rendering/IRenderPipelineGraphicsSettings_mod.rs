use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+IRenderPipelineGraphicsSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "IRenderPipelineGraphicsSettings", feature = "UnityEngine+Rendering+IRenderPipelineGraphicsSettings")]
    interface IRenderPipelineGraphicsSettings, contract = IRenderPipelineGraphicsSettings_Methods {
        methods {
            virtual(1) fn get_isAvailableInPlayerBuild() -> bool;
            virtual(0) fn get_version() -> i32;
        }
    }
}
