use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+ILayoutElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "ILayoutElement", feature = "UnityEngine+UI+ILayoutElement")]
    interface ILayoutElement, contract = ILayoutElement_Methods {
        methods {
            virtual(0) fn CalculateLayoutInputHorizontal();
            virtual(1) fn CalculateLayoutInputVertical();
            virtual(7) fn get_flexibleHeight() -> f32;
            virtual(4) fn get_flexibleWidth() -> f32;
            virtual(8) fn get_layoutPriority() -> i32;
            virtual(5) fn get_minHeight() -> f32;
            virtual(2) fn get_minWidth() -> f32;
            virtual(6) fn get_preferredHeight() -> f32;
            virtual(3) fn get_preferredWidth() -> f32;
        }
    }
}
