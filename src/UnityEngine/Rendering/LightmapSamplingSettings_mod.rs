use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+LightmapSamplingSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "LightmapSamplingSettings", feature = "UnityEngine+Rendering+LightmapSamplingSettings")]
    class LightmapSamplingSettings: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
        }
        fields {
            pub m_Version: i32,
            pub m_UseBicubicLightmapSampling: bool,
        }
        methods {
            ctor fn New();
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_isAvailableInPlayerBuild() -> bool = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_isAvailableInPlayerBuild";
            inst fn UnityEngine_Rendering_IRenderPipelineGraphicsSettings_get_version() -> i32 = "UnityEngine.Rendering.IRenderPipelineGraphicsSettings.get_version";
            inst fn _ctor() = ".ctor";
            inst fn get_useBicubicLightmapSampling() -> bool;
            inst fn set_useBicubicLightmapSampling(value: bool);
        }
    }
}
