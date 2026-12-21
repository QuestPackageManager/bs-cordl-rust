use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+DiscLight")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "DiscLight", feature = "UnityEngine+Experimental+GlobalIllumination+DiscLight")]
    struct DiscLight {
        fields {
            pub entityId: crate::UnityEngine::EntityId,
            pub shadow: bool,
            pub mode: crate::UnityEngine::Experimental::GlobalIllumination::LightMode,
            pub position: crate::UnityEngine::Vector3,
            pub orientation: crate::UnityEngine::Quaternion,
            pub color: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub indirectColor: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub range: f32,
            pub radius: f32,
            pub falloff: crate::UnityEngine::Experimental::GlobalIllumination::FalloffType,
        }
    }
}
