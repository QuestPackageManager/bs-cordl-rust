use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_HMUI+StackLayoutGroup")]
cordl_type! {
    #[il2cpp("HMUI", "StackLayoutGroup", feature = "HMUI+StackLayoutGroup")]
    class StackLayoutGroup: crate::UnityEngine::UI::LayoutGroup, marker = UnityObject {
        fields {
            pub m_ChildForceExpandWidth: bool,
            pub m_ChildForceExpandHeight: bool,
        }
        methods {
            inst fn CalcAlongAxis(axis: i32);
            virtual(28) fn CalculateLayoutInputHorizontal();
            virtual(29) fn CalculateLayoutInputVertical();
            ctor fn New();
            inst fn SetChildrenAlongAxis(axis: i32);
            virtual(37) fn SetLayoutHorizontal();
            virtual(38) fn SetLayoutVertical();
            inst fn _ctor() = ".ctor";
            inst fn get_childForceExpandHeight() -> bool;
            inst fn get_childForceExpandWidth() -> bool;
            inst fn set_childForceExpandHeight(value: bool);
            inst fn set_childForceExpandWidth(value: bool);
        }
    }
}
