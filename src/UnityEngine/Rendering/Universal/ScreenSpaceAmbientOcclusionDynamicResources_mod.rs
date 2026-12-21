use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionDynamicResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionDynamicResources", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionDynamicResources")]
    class ScreenSpaceAmbientOcclusionDynamicResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_BlueNoise256Textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub m_Version: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_BlueNoise256Textures() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>;
            inst fn get_isAvailableInPlayerBuild() -> bool;
            inst fn get_version() -> i32;
            inst fn set_BlueNoise256Textures(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>);
        }
    }
}
