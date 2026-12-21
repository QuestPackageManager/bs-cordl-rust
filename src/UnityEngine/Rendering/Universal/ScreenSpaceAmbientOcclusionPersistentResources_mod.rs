use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPersistentResources"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionPersistentResources", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPersistentResources")]
    class ScreenSpaceAmbientOcclusionPersistentResources: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::IRenderPipelineGraphicsSettings,
            crate::UnityEngine::Rendering::IRenderPipelineResources,
        }
        fields {
            pub m_Shader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_Version: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_Shader() -> __il::Gc<crate::UnityEngine::Shader>;
            inst fn get_isAvailableInPlayerBuild() -> bool;
            inst fn get_version() -> i32;
            inst fn set_Shader(value: __il::Gc<crate::UnityEngine::Shader>);
        }
    }
}
