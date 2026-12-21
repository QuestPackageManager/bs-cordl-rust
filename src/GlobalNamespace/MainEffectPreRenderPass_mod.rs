use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectPreRenderPass")]
cordl_type! {
    #[il2cpp("", "MainEffectPreRenderPass", feature = "MainEffectPreRenderPass")]
    class MainEffectPreRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        types {
            #[cfg(feature = "MainEffectPreRenderPass+PassData")]
            pub PassData = crate::GlobalNamespace::MainEffectPreRenderPass_PassData;
        }
        methods {
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MainEffectPreRenderPass+PassData")]
cordl_type! {
    #[il2cpp("", "MainEffectPreRenderPass/PassData", feature = "MainEffectPreRenderPass+PassData")]
    class MainEffectPreRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub effectContainer: __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
