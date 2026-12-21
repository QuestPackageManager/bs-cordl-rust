use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RenderGraphModule+RendererListResource")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RenderGraphModule", "RendererListResource", feature = "UnityEngine+Rendering+RenderGraphModule+RendererListResource")]
    struct RendererListResource {
        fields {
            pub desc: crate::UnityEngine::Rendering::RendererListParams,
            pub rendererList: crate::UnityEngine::Rendering::RendererList,
        }
        methods {
            inst fn _ctor(desc: __il::ByRef<crate::UnityEngine::Rendering::RendererListParams>) = ".ctor";
        }
    }
}
