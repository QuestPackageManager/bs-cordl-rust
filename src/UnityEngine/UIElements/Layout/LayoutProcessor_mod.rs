use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+LayoutProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "LayoutProcessor", feature = "UnityEngine+UIElements+Layout+LayoutProcessor")]
    class LayoutProcessor: __il::Il2CppObject {
        methods {
            static fn CalculateLayout(node: crate::UnityEngine::UIElements::Layout::LayoutNode, parentWidth: f32, parentHeight: f32, parentDirection: crate::UnityEngine::UIElements::Layout::LayoutDirection);
        }
    }
}
