use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+PostProcessParams")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "PostProcessParams", feature = "UnityEngine+Rendering+Universal+PostProcessParams")]
    struct PostProcessParams {
        fields {
            pub blitMaterial: __il::Gc<crate::UnityEngine::Material>,
            pub requestColorFormat: crate::UnityEngine::Experimental::Rendering::GraphicsFormat,
        }
        methods {
            static fn Create() -> crate::UnityEngine::Rendering::Universal::PostProcessParams;
        }
    }
}
