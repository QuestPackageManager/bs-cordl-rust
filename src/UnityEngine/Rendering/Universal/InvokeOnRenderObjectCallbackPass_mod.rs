use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+InvokeOnRenderObjectCallbackPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "InvokeOnRenderObjectCallbackPass", feature = "UnityEngine+Rendering+Universal+InvokeOnRenderObjectCallbackPass")]
    class InvokeOnRenderObjectCallbackPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+InvokeOnRenderObjectCallbackPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::InvokeOnRenderObjectCallbackPass_PassData;
        }
        methods {
            virtual(10) fn Execute(context: crate::UnityEngine::Rendering::ScriptableRenderContext, renderingData: __il::ByRefMut<crate::UnityEngine::Rendering::Universal::RenderingData>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+InvokeOnRenderObjectCallbackPass+PassData"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "InvokeOnRenderObjectCallbackPass/PassData", feature = "UnityEngine+Rendering+Universal+InvokeOnRenderObjectCallbackPass+PassData")]
    class InvokeOnRenderObjectCallbackPass_PassData: __il::Il2CppObject {
        fields {
            pub colorTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
