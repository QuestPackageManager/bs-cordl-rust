use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlanarMirrorRenderPass")]
cordl_type! {
    #[il2cpp("", "PlanarMirrorRenderPass", feature = "PlanarMirrorRenderPass")]
    class PlanarMirrorRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>,
            pub _cullResults: crate::UnityEngine::Rendering::CullingResults,
        }
        types {
            #[cfg(feature = "PlanarMirrorRenderPass+PassData")]
            pub PassData = crate::GlobalNamespace::PlanarMirrorRenderPass_PassData;
        }
        methods {
            ctor fn New(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            static fn Render(data: __il::Gc<crate::GlobalNamespace::PlanarMirrorRenderPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            inst fn _ctor(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>) = ".ctor";
            inst fn set_cullResults(value: crate::UnityEngine::Rendering::CullingResults);
        }
    }
}
#[cfg(feature = "cordl_class_PlanarMirrorRenderPass+PassData")]
cordl_type! {
    #[il2cpp("", "PlanarMirrorRenderPass/PassData", feature = "PlanarMirrorRenderPass+PassData")]
    class PlanarMirrorRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub mirrorFrameData: __il::Gc<crate::GlobalNamespace::MirrorFrameData>,
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
            pub opaqueList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
            pub transparentList: crate::UnityEngine::Rendering::RenderGraphModule::RendererListHandle,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
