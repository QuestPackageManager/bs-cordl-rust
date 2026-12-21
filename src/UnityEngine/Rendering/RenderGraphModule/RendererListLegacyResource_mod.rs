use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RendererListLegacyResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RendererListLegacyResource", feature = "UnityEngine+Rendering+RenderGraphModule+RendererListLegacyResource")]
    struct RendererListLegacyResource {
        fields {
            pub rendererList: crate::UnityEngine::Rendering::RendererList,
            pub isActive: bool,
        }
        methods {
            inst fn _ctor(active: __il::ByRef<bool>) = ".ctor";
        }
    }
}
