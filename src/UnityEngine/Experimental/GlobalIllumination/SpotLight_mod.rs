use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Experimental+GlobalIllumination+SpotLight")]
cordl_type! {
    #[il2cpp("UnityEngine.Experimental.GlobalIllumination", "SpotLight", feature = "UnityEngine+Experimental+GlobalIllumination+SpotLight")]
    struct SpotLight {
        fields {
            pub entityId: crate::UnityEngine::EntityId,
            pub shadow: bool,
            pub mode: crate::UnityEngine::Experimental::GlobalIllumination::LightMode,
            pub position: crate::UnityEngine::Vector3,
            pub orientation: crate::UnityEngine::Quaternion,
            pub color: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub indirectColor: crate::UnityEngine::Experimental::GlobalIllumination::LinearColor,
            pub range: f32,
            pub sphereRadius: f32,
            pub coneAngle: f32,
            pub innerConeAngle: f32,
            pub falloff: crate::UnityEngine::Experimental::GlobalIllumination::FalloffType,
            pub angularFalloff: crate::UnityEngine::Experimental::GlobalIllumination::AngularFalloffType,
        }
    }
}
