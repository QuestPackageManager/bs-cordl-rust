use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+LayoutGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "LayoutGroup", feature = "UnityEngine+UI+LayoutGroup")]
    class LayoutGroup: crate::UnityEngine::EventSystems::UIBehaviour, contract = LayoutGroup_Methods, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutController,
            crate::UnityEngine::UI::ILayoutElement,
            crate::UnityEngine::UI::ILayoutGroup,
        }
        fields {
            pub m_Padding: __il::Gc<crate::UnityEngine::RectOffset>,
            pub m_ChildAlignment: crate::UnityEngine::TextAnchor,
            pub m_Rect: __il::Gc<crate::UnityEngine::RectTransform>,
            pub m_Tracker: crate::UnityEngine::DrivenRectTransformTracker,
            pub m_TotalMinSize: crate::UnityEngine::Vector2,
            pub m_TotalPreferredSize: crate::UnityEngine::Vector2,
            pub m_TotalFlexibleSize: crate::UnityEngine::Vector2,
            pub m_RectChildren: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::RectTransform>>>,
        }
        methods {
            virtual(28) fn CalculateLayoutInputHorizontal();
            abstract(29) fn CalculateLayoutInputVertical();
            inst fn DelayedSetDirty(rectTransform: __il::Gc<crate::UnityEngine::RectTransform>) -> __il::Gc<crate::System::Collections::IEnumerator>;
            inst fn GetAlignmentOnAxis(axis: i32) -> f32;
            inst fn GetStartOffset(axis: i32, requiredSpaceWithoutPadding: f32) -> f32;
            inst fn GetTotalFlexibleSize(axis: i32) -> f32;
            inst fn GetTotalMinSize(axis: i32) -> f32;
            inst fn GetTotalPreferredSize(axis: i32) -> f32;
            ctor fn New();
            virtual(40) fn OnChildRectTransformDimensionsChange();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(10) fn OnRectTransformDimensionsChange();
            virtual(39) fn OnTransformChildrenChanged();
            inst fn SetChildAlongAxisWithScale_RectTransform_i32_f32_f32_0(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32, pos: f32, scaleFactor: f32) = "SetChildAlongAxisWithScale";
            inst fn SetChildAlongAxisWithScale_f32_1(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32, pos: f32, _cordl_size: f32, scaleFactor: f32) = "SetChildAlongAxisWithScale";
            inst fn SetChildAlongAxis_RectTransform_i32_f32_0(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32, pos: f32) = "SetChildAlongAxis";
            inst fn SetChildAlongAxis_f32_1(rect: __il::Gc<crate::UnityEngine::RectTransform>, axis: i32, pos: f32, _cordl_size: f32) = "SetChildAlongAxis";
            inst fn SetDirty();
            abstract(37) fn SetLayoutHorizontal();
            inst fn SetLayoutInputForAxis(totalMin: f32, totalPreferred: f32, totalFlexible: f32, axis: i32);
            abstract(38) fn SetLayoutVertical();
            inst fn SetProperty<T>(currentValue: __il::ByRefMut<T>, newValue: T);
            inst fn _ctor() = ".ctor";
            inst fn get_childAlignment() -> crate::UnityEngine::TextAnchor;
            virtual(35) fn get_flexibleHeight() -> f32;
            virtual(32) fn get_flexibleWidth() -> f32;
            inst fn get_isRootLayoutGroup() -> bool;
            virtual(36) fn get_layoutPriority() -> i32;
            virtual(33) fn get_minHeight() -> f32;
            virtual(30) fn get_minWidth() -> f32;
            inst fn get_padding() -> __il::Gc<crate::UnityEngine::RectOffset>;
            virtual(34) fn get_preferredHeight() -> f32;
            virtual(31) fn get_preferredWidth() -> f32;
            inst fn get_rectChildren() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::RectTransform>>>;
            inst fn get_rectTransform() -> __il::Gc<crate::UnityEngine::RectTransform>;
            inst fn set_childAlignment(value: crate::UnityEngine::TextAnchor);
            inst fn set_padding(value: __il::Gc<crate::UnityEngine::RectOffset>);
        }
    }
}
