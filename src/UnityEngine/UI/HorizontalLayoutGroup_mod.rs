use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+HorizontalLayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "HorizontalLayoutGroup", feature = "UnityEngine+UI+HorizontalLayoutGroup")]
    class HorizontalLayoutGroup: crate::UnityEngine::UI::HorizontalOrVerticalLayoutGroup, marker = UnityObject {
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
