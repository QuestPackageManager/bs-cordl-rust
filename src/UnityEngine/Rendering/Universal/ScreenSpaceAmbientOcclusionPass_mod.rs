use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionPass", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass")]
    class ScreenSpaceAmbientOcclusionPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub m_SupportsR8RenderTextureFormat: bool,
            pub m_BlueNoiseTextureIndex: i32,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub m_BlueNoiseTextures: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>,
            pub m_CameraTopLeftCorner: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_CameraXExtent: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_CameraYExtent: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_CameraZExtent: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_BlurType: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_BlurTypes,
            pub m_CameraViewProjections: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Matrix4x4>>,
            pub m_ProfilingSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_AOPassDescriptor: crate::UnityEngine::RenderTextureDescriptor,
            pub m_CurrentSettings: __il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings>,
            pub m_SSAOParamsPrev: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_SSAOMaterialParams,
        }
        consts {
            k_AmbientOcclusionParamName: &'static str = "_AmbientOcclusionParam";
            k_SSAOTextureName: &'static str = "_ScreenSpaceOcclusionTexture";
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+BlurTypes")]
            pub BlurTypes = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_BlurTypes;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+SSAOMaterialParams")]
            pub SSAOMaterialParams = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_SSAOMaterialParams;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+SSAOPassData")]
            pub SSAOPassData = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_SSAOPassData;
            #[cfg(feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+ShaderPasses")]
            pub ShaderPasses = crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_ShaderPasses;
        }
        methods {
            static fn ComputeScaleBias(context: __il::ByRef<__il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>>, source: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, destination: __il::ByRef<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>) -> crate::UnityEngine::Vector4;
            inst fn CreateRenderTextureHandles(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, aoTexture: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, blurTexture: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, finalTexture: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            inst fn Dispose();
            inst fn InitSSAOPassData(data: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_SSAOPassData>>);
            ctor fn New();
            virtual(10) fn OnCameraCleanup(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn Setup(featureSettings: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings>>, renderer: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>>, material: __il::ByRefMut<__il::Gc<crate::UnityEngine::Material>>, blueNoiseTextures: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Texture2D>>>>) -> bool;
            inst fn SetupKeywordsAndParameters(settings: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings>>, cameraData: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+BlurTypes"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionPass/BlurTypes")]
    enum ScreenSpaceAmbientOcclusionPass_BlurTypes: i32 {
        Bilateral = 0i32,
        Gaussian = 1i32,
        Kawase = 2i32,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+SSAOMaterialParams"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionPass/SSAOMaterialParams", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+SSAOMaterialParams")]
    struct ScreenSpaceAmbientOcclusionPass_SSAOMaterialParams {
        fields {
            pub orthographicCamera: bool,
            pub aoBlueNoise: bool,
            pub aoInterleavedGradient: bool,
            pub sampleCountHigh: bool,
            pub sampleCountMedium: bool,
            pub sampleCountLow: bool,
            pub sourceDepthNormals: bool,
            pub sourceDepthHigh: bool,
            pub sourceDepthMedium: bool,
            pub sourceDepthLow: bool,
            pub ssaoParams: crate::UnityEngine::Vector4,
        }
        methods {
            inst fn Equals(other: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionPass_SSAOMaterialParams>) -> bool;
            inst fn _ctor(settings: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings>>, isOrthographic: bool) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+SSAOPassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionPass/SSAOPassData", feature = "UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+SSAOPassData")]
    class ScreenSpaceAmbientOcclusionPass_SSAOPassData: __il::Il2CppObject {
        fields {
            pub afterOpaque: bool,
            pub BlurQuality: crate::UnityEngine::Rendering::Universal::ScreenSpaceAmbientOcclusionSettings_BlurQualityOptions,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub directLightingStrength: f32,
            pub cameraColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub AOTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub finalTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub blurTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraNormalsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+ScreenSpaceAmbientOcclusionPass+ShaderPasses"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ScreenSpaceAmbientOcclusionPass/ShaderPasses")]
    enum ScreenSpaceAmbientOcclusionPass_ShaderPasses: i32 {
        AmbientOcclusion = 0i32,
        BilateralAfterOpaque = 4i32,
        BilateralBlurFinal = 3i32,
        BilateralBlurHorizontal = 1i32,
        BilateralBlurVertical = 2i32,
        GaussianAfterOpaque = 7i32,
        GaussianBlurHorizontal = 5i32,
        GaussianBlurVertical = 6i32,
        KawaseAfterOpaque = 9i32,
        KawaseBlur = 8i32,
    }
}
