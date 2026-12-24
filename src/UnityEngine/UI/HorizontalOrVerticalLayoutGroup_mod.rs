use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+HorizontalOrVerticalLayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "HorizontalOrVerticalLayoutGroup", feature = "UnityEngine+UI+HorizontalOrVerticalLayoutGroup")]
    class HorizontalOrVerticalLayoutGroup: crate::UnityEngine::UI::LayoutGroup, contract = HorizontalOrVerticalLayoutGroup_Methods, marker = UnityObject {
        fields {
            pub m_Spacing: f32,
            pub m_ChildForceExpandWidth: bool,
            pub m_ChildForceExpandHeight: bool,
            pub m_ChildControlWidth: bool,
            pub m_ChildControlHeight: bool,
            pub m_ChildScaleWidth: bool,
            pub m_ChildScaleHeight: bool,
            pub m_ReverseArrangement: bool,
        }
        methods {
            inst fn CalcAlongAxis(axis: i32, isVertical: bool);
            inst fn GetChildSizes(child: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32, controlSize: bool, childForceExpand: bool, min: __il::ByRefMut<f32>, preferred: __il::ByRefMut<f32>, flexible: __il::ByRefMut<f32>);
            ctor fn New();
            inst fn SetChildrenAlongAxis(axis: i32, isVertical: bool);
            inst fn _ctor() = ".ctor";
            inst fn get_childControlHeight() -> bool;
            inst fn get_childControlWidth() -> bool;
            inst fn get_childForceExpandHeight() -> bool;
            inst fn get_childForceExpandWidth() -> bool;
            inst fn get_childScaleHeight() -> bool;
            inst fn get_childScaleWidth() -> bool;
            inst fn get_reverseArrangement() -> bool;
            inst fn get_spacing() -> f32;
            inst fn set_childControlHeight(value: bool);
            inst fn set_childControlWidth(value: bool);
            inst fn set_childForceExpandHeight(value: bool);
            inst fn set_childForceExpandWidth(value: bool);
            inst fn set_childScaleHeight(value: bool);
            inst fn set_childScaleWidth(value: bool);
            inst fn set_reverseArrangement(value: bool);
            inst fn set_spacing(value: f32);
        }
    }
}
