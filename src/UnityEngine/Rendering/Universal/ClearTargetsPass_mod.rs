use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ClearTargetsPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ClearTargetsPass", feature = "UnityEngine+Rendering+Universal+ClearTargetsPass")]
    class ClearTargetsPass: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+ClearTargetsPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::ClearTargetsPass_PassData;
        }
        methods {
            ctor fn New();
            static fn Render_RTClearFlags_Color1(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, colorHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, clearFlags: crate::UnityEngine::Rendering::RTClearFlags, clearColor: crate::UnityEngine::Color) = "Render";
            static fn Render_UniversalCameraData0(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, colorHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthHandle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>) = "Render";
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ClearTargetsPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ClearTargetsPass/PassData", feature = "UnityEngine+Rendering+Universal+ClearTargetsPass+PassData")]
    class ClearTargetsPass_PassData: __il::Il2CppObject {
        fields {
            pub color: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depth: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub clearFlags: crate::UnityEngine::Rendering::RTClearFlags,
            pub clearColor: crate::UnityEngine::Color,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
