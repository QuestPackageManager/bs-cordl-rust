use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SetShaderDefaultsPass")]
cordl_type! {
    #[il2cpp("", "SetShaderDefaultsPass", feature = "SetShaderDefaultsPass")]
    class SetShaderDefaultsPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        types {
            #[cfg(feature = "SetShaderDefaultsPass+PassData")]
            pub PassData = crate::GlobalNamespace::SetShaderDefaultsPass_PassData;
        }
        methods {
            static fn ExecutePass(passData: __il::Gc<crate::GlobalNamespace::SetShaderDefaultsPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SetShaderDefaultsPass+PassData")]
cordl_type! {
    #[il2cpp("", "SetShaderDefaultsPass/PassData", feature = "SetShaderDefaultsPass+PassData")]
    class SetShaderDefaultsPass_PassData: __il::Il2CppObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
