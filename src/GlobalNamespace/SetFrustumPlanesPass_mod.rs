use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetFrustumPlanesPass")]
cordl_type! {
    #[il2cpp("", "SetFrustumPlanesPass", feature = "SetFrustumPlanesPass")]
    class SetFrustumPlanesPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass, fields_at = 0x5c {
        fields {
            pub _visualise: bool,
        }
        types {
            #[cfg(feature = "SetFrustumPlanesPass+PassData")]
            pub PassData = crate::GlobalNamespace::SetFrustumPlanesPass_PassData;
        }
        methods {
            static fn ExecutePass(passData: __il::Gc<crate::GlobalNamespace::SetFrustumPlanesPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, visualise: bool);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, visualise: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SetFrustumPlanesPass+PassData")]
cordl_type! {
    #[il2cpp("", "SetFrustumPlanesPass/PassData", feature = "SetFrustumPlanesPass+PassData")]
    class SetFrustumPlanesPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub visualise: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
