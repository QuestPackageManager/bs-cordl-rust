use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+Cookie")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "Cookie", feature = "UnityEngine+Experimental+GlobalIllumination+Cookie")]
    struct Cookie {
        fields {
            pub entityId: crate::UnityEngine::EntityId,
            pub scale: f32,
            pub sizes: crate::UnityEngine::Vector2,
        }
        methods {
            static fn Defaults() -> crate::UnityEngine::Experimental::GlobalIllumination::Cookie;
        }
    }
}
