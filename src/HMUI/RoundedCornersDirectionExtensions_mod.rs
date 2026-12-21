use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+RoundedCornersDirectionExtensions")]
cordl_type! {
    #[il2cpp("HMUI", "RoundedCornersDirectionExtensions", feature = "HMUI+RoundedCornersDirectionExtensions")]
    class RoundedCornersDirectionExtensions: __il::Il2CppObject {
        methods {
            static fn ClampRoundedCornersRadius(direction: crate::HMUI::RoundedCornersDirection, radius: f32, _cordl_size: crate::UnityEngine::Vector2) -> f32;
            static fn GetRoundedCornersMask(direction: crate::HMUI::RoundedCornersDirection) -> crate::UnityEngine::Vector4;
        }
    }
}
