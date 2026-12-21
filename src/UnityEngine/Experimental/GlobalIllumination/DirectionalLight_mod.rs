use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+DirectionalLight")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "DirectionalLight", feature = "UnityEngine+Experimental+GlobalIllumination+DirectionalLight")]
    struct DirectionalLight {
        fields {
            pub entityId: crate::UnityEngine::EntityId,
            pub shadow: bool,
            pub mode: crate::UnityEngine::Experimental::GlobalIllumination::LightMode,
            pub position: crate::UnityEngine::Vector3,
            pub orientation: crate::UnityEngine::Quaternion,
            pub color: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub indirectColor: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub penumbraWidthRadian: f32,
            pub direction: crate::UnityEngine::Vector3,
        }
    }
}
