use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+AlignmentUtils")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "AlignmentUtils", feature = "UnityEngine+UIElements+AlignmentUtils")]
    class AlignmentUtils: __il::Il2CppObject {
        methods {
            static fn CeilToPixelGrid(v: f32, pixelsPerPoint: f32, offset: f32) -> f32;
            static fn RoundToPanelPixelSize(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, v: f32) -> f32;
            static fn RoundToPixelGrid(v: f32, pixelsPerPoint: f32, offset: f32) -> f32;
        }
    }
}
