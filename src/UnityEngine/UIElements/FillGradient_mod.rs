use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+FillGradient")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "FillGradient", feature = "UnityEngine+UIElements+FillGradient")]
    struct FillGradient {
        fields {
            pub _gradient_k__BackingField: __il::Gc<crate::UnityEngine::Gradient>,
            pub _gradientType_k__BackingField: crate::UnityEngine::UIElements::GradientType,
            pub _addressMode_k__BackingField: crate::UnityEngine::UIElements::AddressMode,
            pub _start_k__BackingField: crate::UnityEngine::Vector2,
            pub _end_k__BackingField: crate::UnityEngine::Vector2,
            pub _center_k__BackingField: crate::UnityEngine::Vector2,
            pub _focus_k__BackingField: crate::UnityEngine::Vector2,
            pub _radius_k__BackingField: f32,
        }
    }
}
