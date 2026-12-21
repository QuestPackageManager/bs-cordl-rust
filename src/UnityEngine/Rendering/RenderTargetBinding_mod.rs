use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderTargetBinding")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "RenderTargetBinding", feature = "UnityEngine+Rendering+RenderTargetBinding")]
    struct RenderTargetBinding {
        fields {
            pub m_ColorRenderTargets: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>,
            pub m_DepthRenderTarget: crate::UnityEngine::Rendering::RenderTargetIdentifier,
            pub m_ColorLoadActions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferLoadAction>>,
            pub m_ColorStoreActions: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferStoreAction>>,
            pub m_DepthLoadAction: crate::UnityEngine::Rendering::RenderBufferLoadAction,
            pub m_DepthStoreAction: crate::UnityEngine::Rendering::RenderBufferStoreAction,
            pub m_Flags: crate::UnityEngine::Rendering::RenderTargetFlags,
        }
        methods {
            inst fn get_colorLoadActions() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferLoadAction>>;
            inst fn get_colorRenderTargets() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderTargetIdentifier>>;
            inst fn get_colorStoreActions() -> __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderBufferStoreAction>>;
            inst fn get_depthLoadAction() -> crate::UnityEngine::Rendering::RenderBufferLoadAction;
            inst fn get_depthRenderTarget() -> crate::UnityEngine::Rendering::RenderTargetIdentifier;
            inst fn get_depthStoreAction() -> crate::UnityEngine::Rendering::RenderBufferStoreAction;
            inst fn get_flags() -> crate::UnityEngine::Rendering::RenderTargetFlags;
        }
    }
}
