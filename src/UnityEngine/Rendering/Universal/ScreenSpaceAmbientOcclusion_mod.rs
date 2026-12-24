use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusion")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusion", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusion")]
    class ScreenSpaceAmbientOcclusion: crate::UnityEngine::Rendering::Universal::ScriptableRendererFeature, marker = UnityObject {
        fields {
            pub m_Settings: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings>,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_SSAOPass: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass>,
            pub m_Shader: __il::Gc<crate::UnityEngine::Shader>,
            pub m_BlueNoise256Textures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
        }
        consts {
            k_AOBlueNoiseKeyword: &'static str = "_BLUE_NOISE";
            k_AOInterleavedGradientKeyword: &'static str = "_INTERLEAVED_GRADIENT";
            k_OrthographicCameraKeyword: &'static str = "_ORTHOGRAPHIC";
            k_SampleCountHighKeyword: &'static str = "_SAMPLE_COUNT_HIGH";
            k_SampleCountLowKeyword: &'static str = "_SAMPLE_COUNT_LOW";
            k_SampleCountMediumKeyword: &'static str = "_SAMPLE_COUNT_MEDIUM";
            k_SourceDepthHighKeyword: &'static str = "_SOURCE_DEPTH_HIGH";
            k_SourceDepthLowKeyword: &'static str = "_SOURCE_DEPTH_LOW";
            k_SourceDepthMediumKeyword: &'static str = "_SOURCE_DEPTH_MEDIUM";
            k_SourceDepthNormalsKeyword: &'static str = "_SOURCE_DEPTH_NORMALS";
        }
        methods {
            virtual(9) fn AddRenderPasses(renderer: __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            virtual(7) fn Create();
            virtual(11) fn Dispose(disposing: bool);
            ctor fn New();
            inst fn TryPrepareResources() -> bool;
            inst fn _ctor() = ".ctor";
            inst fn get_settings() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings> as __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings>>;
        }
    }
}
