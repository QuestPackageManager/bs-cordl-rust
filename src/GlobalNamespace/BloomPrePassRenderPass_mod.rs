use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BloomPrePassRenderPass")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRenderPass", feature = "BloomPrePassRenderPass")]
    class BloomPrePassRenderPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _effectOverride: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
        }
        types {
            #[cfg(feature = "BloomPrePassRenderPass+PassData")]
            pub PassData = crate::GlobalNamespace::BloomPrePassRenderPass_PassData;
        }
        methods {
            static fn ExecutePass(passData: __il::Gc<crate::GlobalNamespace::BloomPrePassRenderPass_PassData>, context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>);
            ctor fn New(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, effectOverride: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(evt: crate::UnityEngine::Rendering::Universal::RenderPassEvent, effectOverride: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BloomPrePassRenderPass+PassData")]
cordl_type! {
    #[il2cpp("", "BloomPrePassRenderPass/PassData", feature = "BloomPrePassRenderPass+PassData")]
    class BloomPrePassRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub renderer: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>,
            pub effect: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
            pub lightsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
