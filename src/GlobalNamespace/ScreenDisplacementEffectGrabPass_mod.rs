use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenDisplacementEffectGrabPass")]
cordl_type! {
    #[il2cpp("", "ScreenDisplacementEffectGrabPass", feature = "ScreenDisplacementEffectGrabPass")]
    class ScreenDisplacementEffectGrabPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _blitMaterial: __il::Gc<crate::UnityEngine::Material>,
        }
        types {
            #[cfg(feature = "ScreenDisplacementEffectGrabPass+PassData")]
            pub PassData = crate::GlobalNamespace::ScreenDisplacementEffectGrabPass_PassData;
        }
        methods {
            inst fn Dispose();
            ctor fn New(blitShader: __il::Gc<crate::UnityEngine::Shader>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            static fn Render(data: __il::Gc<crate::GlobalNamespace::ScreenDisplacementEffectGrabPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            inst fn _ctor(blitShader: __il::Gc<crate::UnityEngine::Shader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScreenDisplacementEffectGrabPass+PassData")]
cordl_type! {
    #[il2cpp("", "ScreenDisplacementEffectGrabPass/PassData", feature = "ScreenDisplacementEffectGrabPass+PassData")]
    class ScreenDisplacementEffectGrabPass_PassData: __il::Il2CppObject {
        fields {
            pub blitMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub activeColorTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
