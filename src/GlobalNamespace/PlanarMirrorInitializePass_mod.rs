use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlanarMirrorInitializePass")]
cordl_type! {
    #[il2cpp("", "PlanarMirrorInitializePass", feature = "PlanarMirrorInitializePass")]
    class PlanarMirrorInitializePass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>,
            pub _reflectedViewLeft: crate::UnityEngine::Matrix4x4,
            pub _reflectedProjLeft: crate::UnityEngine::Matrix4x4,
            pub _reflectedViewRight: crate::UnityEngine::Matrix4x4,
            pub _reflectedProjRight: crate::UnityEngine::Matrix4x4,
        }
        methods {
            ctor fn New(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn SetReflectedMatricesLeft(reflectedViewLeft: crate::UnityEngine::Matrix4x4, reflectedProjLeft: crate::UnityEngine::Matrix4x4);
            inst fn SetReflectedMatricesRight(reflectedViewRight: crate::UnityEngine::Matrix4x4, reflectedProjRight: crate::UnityEngine::Matrix4x4);
            inst fn _ctor(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, mirrorRenderer: __il::Gc<crate::GlobalNamespace::MirrorRendererSO>) = ".ctor";
        }
    }
}
