use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+TransparentSettingsPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "TransparentSettingsPass", feature = "UnityEngine+Rendering+Universal+TransparentSettingsPass")]
    class TransparentSettingsPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub m_shouldReceiveShadows: bool,
        }
        methods {
            static fn ExecutePass(rasterCommandBuffer: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shadowReceiveSupported: bool);
            inst fn Setup() -> bool;
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, shadowReceiveSupported: bool) = ".ctor";
        }
    }
}
