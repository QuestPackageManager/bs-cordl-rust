use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+Layout+ILayoutProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.Layout", "ILayoutProcessor", feature = "UnityEngine+UIElements+Layout+ILayoutProcessor")]
    interface ILayoutProcessor, contract = ILayoutProcessor_Methods {
        methods {
            virtual(0) fn CalculateLayout(node: crate::UnityEngine::UIElements::Layout::LayoutNode, parentWidth: f32, parentHeight: f32, parentDirection: crate::UnityEngine::UIElements::Layout::LayoutDirection);
        }
    }
}
