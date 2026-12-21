use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_ScreenDisplacementEffectDrawPass")]
cordl_type! {
    #[il2cpp("", "ScreenDisplacementEffectDrawPass", feature = "ScreenDisplacementEffectDrawPass")]
    class ScreenDisplacementEffectDrawPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _filteringSettings: crate::UnityEngine::Rendering::FilteringSettings,
        }
        types {
            #[cfg(feature = "ScreenDisplacementEffectDrawPass+PassData")]
            pub PassData = crate::GlobalNamespace::ScreenDisplacementEffectDrawPass_PassData;
        }
        methods {
            inst fn Dispose();
            ctor fn New(layerMask: crate::UnityEngine::LayerMask);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            static fn Render(data: __il::Gc<crate::GlobalNamespace::ScreenDisplacementEffectDrawPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            inst fn _ctor(layerMask: crate::UnityEngine::LayerMask) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_ScreenDisplacementEffectDrawPass+PassData")]
cordl_type! {
    #[il2cpp("", "ScreenDisplacementEffectDrawPass/PassData", feature = "ScreenDisplacementEffectDrawPass+PassData")]
    class ScreenDisplacementEffectDrawPass_PassData: __il::Il2CppObject {
        fields {
            pub rendererListHandle: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
