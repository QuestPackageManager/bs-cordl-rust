use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::BasePopupField_2<T, T>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+PopupField_1")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "PopupField`1", feature = "UnityEngine+UIElements+PopupField_1")]
    class PopupField_1<T>: crate::UnityEngine::UIElements::BasePopupField_2<T, T>, parent_fields = 0x2d8 {
        __cordl_parent_m_LabelWidthRatio: f32,
        __cordl_parent_m_LabelExtraPadding: f32,
        __cordl_parent_m_LabelBaseMinWidth: f32,
        __cordl_parent_m_VisualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_expressionEvaluated: __il::Gc<crate::System::Action_1<__il::Gc<crate::UnityEngine::ExpressionEvaluator_Expression>>>,
        __cordl_parent_viewDataRestored: __il::Gc<crate::System::Action>,
        __cordl_parent_m_Value: T,
        __cordl_parent_onValidateValue: __il::Gc<crate::System::Func_2<T, T>>,
        __cordl_parent__dispatchMode_k__BackingField: crate::UnityEngine::UIElements::DispatchMode,
        __cordl_parent__labelElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_ShowMixedValue: bool,
        __cordl_parent_m_MixedValueLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_SkipValidation: bool,
        __cordl_parent_m_CachedContextWidthElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_m_CachedInspectorElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingStarted_k__BackingField: __il::Gc<crate::System::Action>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingEnded_k__BackingField: __il::Gc<crate::System::Action>,
        __cordl_parent_m_Choices: __il::Gc<crate::System::Collections::Generic::List_1<T>>,
        __cordl_parent_m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
        __cordl_parent_m_ArrowElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_m_ScheduledShowMenuItem: __il::Gc<crate::UnityEngine::UIElements::IVisualElementScheduledItem>,
        __cordl_parent_m_FormatSelectedValueCallback: __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppString>>>,
        __cordl_parent_m_FormatListItemCallback: __il::Gc<crate::System::Func_2<T, __il::Gc<__il::Il2CppString>>>,
        __cordl_parent_createMenuCallback: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::AbstractGenericMenu>>>,
        __cordl_parent_m_GenericMenu: __il::Gc<crate::UnityEngine::UIElements::AbstractGenericMenu>,
        __cordl_parent_m_AutoCloseMenu: bool,
    } {
        fields {
            pub m_Index: i32,
        }
        methods {
            virtual(162) fn AddMenuItems(menu: __il::Gc<crate::UnityEngine::UIElements::AbstractGenericMenu>);
            inst fn ChangeValueFromMenu(menuItem: T);
            virtual(161) fn GetListItemToDisplay(value: T) -> __il::Gc<__il::Il2CppString>;
            virtual(160) fn GetValueToDisplay() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(label: __il::Gc<__il::Il2CppString>);
            virtual(159) fn SetValueWithoutNotify(newValue: T);
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_index() -> i32;
            virtual(148) fn get_value() -> T;
            inst fn set_index(value: i32);
            virtual(149) fn set_value(value: T);
        }
    }
}
