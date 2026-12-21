use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlanarMirrorBloomPass")]
cordl_type! {
    #[il2cpp("", "PlanarMirrorBloomPass", feature = "PlanarMirrorBloomPass")]
    class PlanarMirrorBloomPass: crate::UnityEngine::Rendering::Universal::ScriptableRenderPass {
        fields {
            pub _effectOverride: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
            pub _tempTextureHandles: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
        }
        types {
            #[cfg(feature = "PlanarMirrorBloomPass+PassData")]
            pub PassData = crate::GlobalNamespace::PlanarMirrorBloomPass_PassData;
        }
        methods {
            static fn ExecutePass(data: __il::Gc<crate::GlobalNamespace::PlanarMirrorBloomPass_PassData>, context: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::UnsafeGraphContext>);
            ctor fn New(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, effectOverride: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>);
            virtual(11) fn RecordRenderGraph(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, frameData: __il::Gc<crate::UnityEngine::Rendering::ContextContainer>);
            inst fn _ctor(renderPassEvent: crate::UnityEngine::Rendering::Universal::RenderPassEvent, effectOverride: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_PlanarMirrorBloomPass+PassData")]
cordl_type! {
    #[il2cpp("", "PlanarMirrorBloomPass/PassData", feature = "PlanarMirrorBloomPass+PassData")]
    class PlanarMirrorBloomPass_PassData: __il::Il2CppObject {
        fields {
            pub cameraData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalCameraData>,
            pub mirrorFrameData: __il::Gc<crate::GlobalNamespace::MirrorFrameData>,
            pub renderer: __il::Gc<crate::GlobalNamespace::BloomPrePassRendererSO>,
            pub effect: __il::Gc<crate::GlobalNamespace::BloomPrePassEffectSO>,
            pub lightsTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub destinationTexture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub tempTextures: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle>>,
            pub xr: __il::Gc<crate::UnityEngine::Experimental::Rendering::XRPass>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
