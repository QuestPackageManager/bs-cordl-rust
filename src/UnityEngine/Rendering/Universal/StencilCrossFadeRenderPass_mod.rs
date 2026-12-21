use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StencilCrossFadeRenderPass")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "StencilCrossFadeRenderPass", feature = "UnityEngine+Rendering+Universal+StencilCrossFadeRenderPass")]
    class StencilCrossFadeRenderPass: __il::Il2CppObject {
        fields {
            pub m_StencilDitherMaskSeedMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
            pub _StencilDitherPattern: i32,
            pub _StencilRefDitherMask: i32,
            pub _StencilWriteDitherMask: i32,
            pub m_ProfilingSampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+StencilCrossFadeRenderPass+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::StencilCrossFadeRenderPass_PassData;
        }
        methods {
            inst fn Dispose();
            static fn ExecutePass(cmd: __il::Gc<crate::UnityEngine::Rendering::RasterCommandBuffer>, depthTarget: __il::Gc<crate::UnityEngine::Rendering::RTHandle>, stencilDitherMaskSeedMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>);
            ctor fn New(shader: __il::Gc<crate::UnityEngine::Shader>);
            inst fn Render(renderGraph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, context: crate::UnityEngine::Rendering::ScriptableRenderContext, depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle);
            inst fn _ctor(shader: __il::Gc<crate::UnityEngine::Shader>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+StencilCrossFadeRenderPass+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "StencilCrossFadeRenderPass/PassData", feature = "UnityEngine+Rendering+Universal+StencilCrossFadeRenderPass+PassData")]
    class StencilCrossFadeRenderPass_PassData: __il::Il2CppObject {
        fields {
            pub depthTarget: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub stencilDitherMaskSeedMaterials: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::Material>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
