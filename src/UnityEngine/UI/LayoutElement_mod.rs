use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+LayoutElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "LayoutElement", feature = "UnityEngine+UI+LayoutElement")]
    class LayoutElement: crate::UnityEngine::EventSystems::UIBehaviour, marker = UnityObject {
        implements {
            crate::UnityEngine::UI::ILayoutElement,
            crate::UnityEngine::UI::ILayoutIgnorer,
        }
        fields {
            pub m_IgnoreLayout: bool,
            pub m_MinWidth: f32,
            pub m_MinHeight: f32,
            pub m_PreferredWidth: f32,
            pub m_PreferredHeight: f32,
            pub m_FlexibleWidth: f32,
            pub m_FlexibleHeight: f32,
            pub m_LayoutPriority: i32,
        }
        methods {
            virtual(29) fn CalculateLayoutInputHorizontal();
            virtual(30) fn CalculateLayoutInputVertical();
            ctor fn New();
            virtual(11) fn OnBeforeTransformParentChanged();
            virtual(13) fn OnDidApplyAnimationProperties();
            virtual(7) fn OnDisable();
            virtual(5) fn OnEnable();
            virtual(12) fn OnTransformParentChanged();
            inst fn SetDirty();
            inst fn _ctor() = ".ctor";
            virtual(41) fn get_flexibleHeight() -> f32;
            virtual(39) fn get_flexibleWidth() -> f32;
            virtual(27) fn get_ignoreLayout() -> bool;
            virtual(43) fn get_layoutPriority() -> i32;
            virtual(33) fn get_minHeight() -> f32;
            virtual(31) fn get_minWidth() -> f32;
            virtual(37) fn get_preferredHeight() -> f32;
            virtual(35) fn get_preferredWidth() -> f32;
            virtual(42) fn set_flexibleHeight(value: f32);
            virtual(40) fn set_flexibleWidth(value: f32);
            virtual(28) fn set_ignoreLayout(value: bool);
            virtual(44) fn set_layoutPriority(value: i32);
            virtual(34) fn set_minHeight(value: f32);
            virtual(32) fn set_minWidth(value: f32);
            virtual(38) fn set_preferredHeight(value: f32);
            virtual(36) fn set_preferredWidth(value: f32);
        }
    }
}
