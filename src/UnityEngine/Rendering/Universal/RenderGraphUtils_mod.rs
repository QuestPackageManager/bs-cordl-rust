use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderGraphUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderGraphUtils", feature = "UnityEngine+Rendering+Universal+RenderGraphUtils")]
    class RenderGraphUtils: __il::Il2CppObject {
        consts {
            DBufferSize: i32 = 3i32;
            GBufferSize: i32 = 7i32;
            LightTextureSize: i32 = 4i32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+RenderGraphUtils+PassData")]
            pub PassData = crate::UnityEngine::Rendering::Universal::RenderGraphUtils_PassData;
        }
        methods {
            static fn SetGlobalTexture(graph: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::RenderGraph>, nameId: i32, handle: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle, passName: __il::Gc<__il::Il2CppString>, file: __il::Gc<__il::Il2CppString>, line: i32);
            static fn UseDBufferIfValid(builder: __il::Gc<crate::UnityEngine::Rendering::RenderGraphModule::IRasterRenderGraphBuilder>, resourceData: __il::Gc<crate::UnityEngine::Rendering::Universal::UniversalResourceData>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+RenderGraphUtils+PassData")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "RenderGraphUtils/PassData", feature = "UnityEngine+Rendering+Universal+RenderGraphUtils+PassData")]
    class RenderGraphUtils_PassData: __il::Il2CppObject {
        fields {
            pub texture: crate::UnityEngine::Rendering::RenderGraphModule::TextureHandle,
            pub nameID: i32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
