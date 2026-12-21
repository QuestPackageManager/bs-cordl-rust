use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+URPReflectionProbeSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "URPReflectionProbeSettings", feature = "UnityEngine+Rendering+URPReflectionProbeSettings")]
    class URPReflectionProbeSettings: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub version: i32,
            pub useReflectionProbeRotation: bool,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
            inst fn get_UseReflectionProbeRotation() -> bool;
        }
    }
}
