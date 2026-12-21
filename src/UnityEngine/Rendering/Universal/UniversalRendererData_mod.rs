use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+UniversalRendererData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "UniversalRendererData", feature = "UnityEngine+Rendering+Universal+UniversalRendererData")]
    class UniversalRendererData: crate::UnityEngine::Rendering::Universal::ScriptableRendererData {
        implements {
            crate::UnityEngine::ISerializationCallbackReceiver,
        }
        fields {
            pub xrSystemData: __il::Gc<crate::UnityEngine::Rendering::Universal::XRSystemData>,
            pub postProcessData: __il::Gc<crate::UnityEngine::Rendering::Universal::PostProcessData>,
            pub m_AssetVersion: i32,
            pub m_OpaqueLayerMask: crate::UnityEngine::LayerMask,
            pub m_TransparentLayerMask: crate::UnityEngine::LayerMask,
            pub m_DefaultStencilState: __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>,
            pub m_ShadowTransparentReceive: bool,
            pub m_RenderingMode: crate::UnityEngine::Rendering::Universal::RenderingMode,
            pub m_DepthPrimingMode: crate::UnityEngine::Rendering::Universal::DepthPrimingMode,
            pub m_CopyDepthMode: crate::UnityEngine::Rendering::Universal::CopyDepthMode,
            pub m_DepthAttachmentFormat: crate::UnityEngine::Rendering::Universal::DepthFormat,
            pub m_DepthTextureFormat: crate::UnityEngine::Rendering::Universal::DepthFormat,
            pub m_AccurateGbufferNormals: bool,
            pub m_IntermediateTextureMode: crate::UnityEngine::Rendering::Universal::IntermediateTextureMode,
        }
        consts {
            k_LatestAssetVersion: i32 = 2i32;
        }
        methods {
            virtual(4) fn Create() -> __il::Gc<crate::UnityEngine::Rendering::Universal::ScriptableRenderer>;
            ctor fn New();
            virtual(6) fn OnEnable();
            inst fn ReloadAllNullProperties();
            inst fn UnityEngine_ISerializationCallbackReceiver_OnAfterDeserialize() = "UnityEngine.ISerializationCallbackReceiver.OnAfterDeserialize";
            inst fn UnityEngine_ISerializationCallbackReceiver_OnBeforeSerialize() = "UnityEngine.ISerializationCallbackReceiver.OnBeforeSerialize";
            inst fn _ctor() = ".ctor";
            inst fn get_accurateGbufferNormals() -> bool;
            inst fn get_copyDepthMode() -> crate::UnityEngine::Rendering::Universal::CopyDepthMode;
            inst fn get_defaultStencilState() -> __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>;
            inst fn get_depthAttachmentFormat() -> crate::UnityEngine::Rendering::Universal::DepthFormat;
            inst fn get_depthPrimingMode() -> crate::UnityEngine::Rendering::Universal::DepthPrimingMode;
            inst fn get_depthTextureFormat() -> crate::UnityEngine::Rendering::Universal::DepthFormat;
            inst fn get_intermediateTextureMode() -> crate::UnityEngine::Rendering::Universal::IntermediateTextureMode;
            inst fn get_opaqueLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn get_renderingMode() -> crate::UnityEngine::Rendering::Universal::RenderingMode;
            inst fn get_shadowTransparentReceive() -> bool;
            inst fn get_transparentLayerMask() -> crate::UnityEngine::LayerMask;
            inst fn set_accurateGbufferNormals(value: bool);
            inst fn set_copyDepthMode(value: crate::UnityEngine::Rendering::Universal::CopyDepthMode);
            inst fn set_defaultStencilState(value: __il::Gc<crate::UnityEngine::Rendering::Universal::StencilStateData>);
            inst fn set_depthAttachmentFormat(value: crate::UnityEngine::Rendering::Universal::DepthFormat);
            inst fn set_depthPrimingMode(value: crate::UnityEngine::Rendering::Universal::DepthPrimingMode);
            inst fn set_depthTextureFormat(value: crate::UnityEngine::Rendering::Universal::DepthFormat);
            inst fn set_intermediateTextureMode(value: crate::UnityEngine::Rendering::Universal::IntermediateTextureMode);
            inst fn set_opaqueLayerMask(value: crate::UnityEngine::LayerMask);
            inst fn set_renderingMode(value: crate::UnityEngine::Rendering::Universal::RenderingMode);
            inst fn set_shadowTransparentReceive(value: bool);
            inst fn set_transparentLayerMask(value: crate::UnityEngine::LayerMask);
        }
    }
}
