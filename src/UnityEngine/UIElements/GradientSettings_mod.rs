use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+GradientSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "GradientSettings", feature = "UnityEngine+UIElements+GradientSettings")]
    struct GradientSettings {
        fields {
            pub gradientType: crate::UnityEngine::UIElements::GradientType,
            pub addressMode: crate::UnityEngine::UIElements::AddressMode,
            pub radialFocus: crate::UnityEngine::Vector2,
            pub location: crate::UnityEngine::RectInt,
        }
    }
}
