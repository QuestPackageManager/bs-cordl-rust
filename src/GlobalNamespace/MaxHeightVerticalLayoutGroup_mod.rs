use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MaxHeightVerticalLayoutGroup")]
cordl_type! {
    #[il2cpp("", "MaxHeightVerticalLayoutGroup", feature = "MaxHeightVerticalLayoutGroup")]
    class MaxHeightVerticalLayoutGroup: crate::UnityEngine::UI::HorizontalOrVerticalLayoutGroup, fields_at = 0x6b, marker = UnityObject {
        fields {
            pub _useMaxHeight: bool,
            pub _maxHeight: f32,
        }
        methods {
            virtual(28) fn CalculateLayoutInputHorizontal();
            virtual(29) fn CalculateLayoutInputVertical();
            ctor fn New();
            virtual(37) fn SetLayoutHorizontal();
            virtual(38) fn SetLayoutVertical();
            inst fn SetMaxWidthAndHeight();
            inst fn _ctor() = ".ctor";
            inst fn get_maxHeight() -> f32;
            inst fn set_maxHeight(value: f32);
        }
    }
}
