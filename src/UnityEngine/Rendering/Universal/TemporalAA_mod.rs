use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TemporalAA")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TemporalAA", feature = "UnityEngine+Rendering+Universal+TemporalAA")]
    class TemporalAA: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+TemporalAA+JitterFunc")]
            pub JitterFunc = crate::UnityEngine::Rendering::Universal::TemporalAA_JitterFunc;
            #[cfg(feature = "UnityEngine+Rendering+Universal+TemporalAA+Settings")]
            pub Settings = crate::UnityEngine::Rendering::Universal::TemporalAA_Settings;
            #[cfg(feature = "UnityEngine+Rendering+Universal+TemporalAA+ShaderConstants")]
            pub ShaderConstants = crate::UnityEngine::Rendering::Universal::TemporalAA_ShaderConstants;
            #[cfg(feature = "UnityEngine+Rendering+Universal+TemporalAA+ShaderKeywords")]
            pub ShaderKeywords = crate::UnityEngine::Rendering::Universal::TemporalAA_ShaderKeywords;
            #[cfg(feature = "UnityEngine+Rendering+Universal+TemporalAA+TaaPassData")]
            pub TaaPassData = crate::UnityEngine::Rendering::Universal::TemporalAA_TaaPassData;
        }
        methods {
            static fn CalculateFilterWeights(settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::TemporalAA_Settings>) -> __il::Gc<__il::Il2CppArray<f32>>;
            static fn CalculateJitter(frameIndex: i32, jitter: __il::ByRefMut<crate::UnityEngine::Vector2>, allowScaling: __il::ByRefMut<bool>);
            static fn CalculateJitterMatrix(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, jitterFunc: __il::Gc<crate::UnityEngine::Rendering::Universal::TemporalAA_JitterFunc>) -> crate::UnityEngine::Matrix4x4;
            static fn CalculateTaaFrameIndex(settings: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::TemporalAA_Settings>) -> i32;
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, taaMaterial: __il::Gc<crate::UnityEngine::Material>, cameraData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::CameraData>, source: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, destination: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, motionVectors: __il::Gc<crate::UnityEngine::RenderTexture>);
            static fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, taaMaterial: __il::Gc<crate::UnityEngine::Material>, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, srcColor: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, srcDepth: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, srcMotionVectors: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>, dstColor: __il::ByRefMut<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>);
            static fn TemporalAADescFromCameraDesc(cameraDesc: __il::ByRefMut<crate::UnityEngine::RenderTextureDescriptor>) -> crate::UnityEngine::RenderTextureDescriptor;
            static fn ValidateAndWarn(cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>, isSTPRequested: bool) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TemporalAA+JitterFunc")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TemporalAA/JitterFunc", feature = "UnityEngine+Rendering+Universal+TemporalAA+JitterFunc")]
    class TemporalAA_JitterFunc: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(frameIndex: i32, jitter: __il::ByRefMut<crate::UnityEngine::Vector2>, allowScaling: __il::ByRefMut<bool>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(jitter: __il::ByRefMut<crate::UnityEngine::Vector2>, allowScaling: __il::ByRefMut<bool>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(frameIndex: i32, jitter: __il::ByRefMut<crate::UnityEngine::Vector2>, allowScaling: __il::ByRefMut<bool>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TemporalAA+Settings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TemporalAA/Settings", feature = "UnityEngine+Rendering+Universal+TemporalAA+Settings")]
    struct TemporalAA_Settings {
        fields {
            pub m_Quality: crate::UnityEngine::Rendering::Universal::TemporalAAQuality,
            pub m_FrameInfluence: f32,
            pub m_JitterScale: f32,
            pub m_MipBias: f32,
            pub m_VarianceClampScale: f32,
            pub m_ContrastAdaptiveSharpening: f32,
            pub resetHistoryFrames: i32,
            pub jitterFrameCountOffset: i32,
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::TemporalAA_Settings;
            inst fn get_baseBlendFactor() -> f32;
            inst fn get_contrastAdaptiveSharpening() -> f32;
            inst fn get_jitterScale() -> f32;
            inst fn get_mipBias() -> f32;
            inst fn get_quality() -> crate::UnityEngine::Rendering::Universal::TemporalAAQuality;
            inst fn get_varianceClampScale() -> f32;
            inst fn set_baseBlendFactor(value: f32);
            inst fn set_contrastAdaptiveSharpening(value: f32);
            inst fn set_jitterScale(value: f32);
            inst fn set_mipBias(value: f32);
            inst fn set_quality(value: crate::UnityEngine::Rendering::Universal::TemporalAAQuality);
            inst fn set_varianceClampScale(value: f32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TemporalAA+ShaderConstants")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TemporalAA/ShaderConstants", feature = "UnityEngine+Rendering+Universal+TemporalAA+ShaderConstants")]
    class TemporalAA_ShaderConstants: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TemporalAA+ShaderKeywords")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TemporalAA/ShaderKeywords", feature = "UnityEngine+Rendering+Universal+TemporalAA+ShaderKeywords")]
    class TemporalAA_ShaderKeywords: __il::Il2CppObject {}
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TemporalAA+TaaPassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TemporalAA/TaaPassData", feature = "UnityEngine+Rendering+Universal+TemporalAA+TaaPassData")]
    class TemporalAA_TaaPassData: __il::Il2CppObject {
        fields {
            pub dstTex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub srcColorTex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub srcDepthTex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub srcMotionVectorTex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub srcTaaAccumTex: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub material: __il::Gc<crate::UnityEngine::Material>,
            pub passIndex: i32,
            pub taaFrameInfluence: f32,
            pub taaVarianceClampScale: f32,
            pub taaFilterWeights: __il::Gc<__il::Il2CppArray<f32>>,
            pub taaLowPrecisionSource: bool,
            pub taaAlphaOutput: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
