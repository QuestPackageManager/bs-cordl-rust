use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+ImportResourceParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "ImportResourceParams", feature = "UnityEngine+Rendering+RenderGraphModule+ImportResourceParams")]
    struct ImportResourceParams {
        fields {
            pub clearOnFirstUse: bool,
            pub clearColor: crate::UnityEngine::Color,
            pub discardOnLastUse: bool,
            pub textureUVOrigin: crate::UnityEngine::Rendering::RenderGraphModule::TextureUVOrigin,
        }
    }
}
