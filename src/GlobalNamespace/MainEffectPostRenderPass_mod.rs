use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MainEffectPostRenderPass")]
cordl_type! {
    #[il2cpp("", "MainEffectPostRenderPass", feature = "MainEffectPostRenderPass")]
    class MainEffectPostRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        types {
            #[cfg(feature = "MainEffectPostRenderPass+PassData")]
            pub PassData = crate::GlobalNamespace::MainEffectPostRenderPass_PassData;
        }
        methods {
            static fn ExecuteNoPostProcessPass(passData: __il::Gc<crate::GlobalNamespace::MainEffectPostRenderPass_PassData>, context: crate::UnityEngine::Rendering::RenderGraphModule::RasterGraphContext);
            static fn ExecutePyramidBloomPass(passData: __il::Gc<crate::GlobalNamespace::MainEffectPostRenderPass_PassData>, context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_MainEffectPostRenderPass+PassData")]
cordl_type! {
    #[il2cpp("", "MainEffectPostRenderPass/PassData", feature = "MainEffectPostRenderPass+PassData")]
    class MainEffectPostRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub effectContainer: __il::Gc<crate::GlobalNamespace::MainEffectContainerSO>,
            pub fadeValue: f32,
            pub activeColorTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub copyColor: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub bloomTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
