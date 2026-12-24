use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+VerticalLayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "VerticalLayoutGroup", feature = "UnityEngine+UI+VerticalLayoutGroup")]
    class VerticalLayoutGroup: crate::UnityEngine::UI::HorizontalOrVerticalLayoutGroup, marker = UnityObject {
        methods {
            virtual(28) fn CalculateLayoutInputHorizontal();
            virtual(29) fn CalculateLayoutInputVertical();
            ctor fn New();
            virtual(37) fn SetLayoutHorizontal();
            virtual(38) fn SetLayoutVertical();
            inst fn _ctor() = ".ctor";
        }
    }
}
