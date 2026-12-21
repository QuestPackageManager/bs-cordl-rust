use crate::__cordl::prelude::*;
// The parent, `crate::UnityEngine::UIElements::BaseField_1<TValueType>`,
// stores a type parameter, so where it ends is different for each type.
// IL2CPP puts the fields of this class right after that. `parent_fields`
// repeats the ones of the parent for Rust to find the same offsets.
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BasePopupField_2")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BasePopupField`2", feature = "UnityEngine+UIElements+BasePopupField_2")]
    class BasePopupField_2<TValueType, TValueChoice>: crate::UnityEngine::UIElements::BaseField_1<TValueType>, parent_fields = 0x4b8 {
        __cordl_parent_m_LabelWidthRatio: f32,
        __cordl_parent_m_LabelExtraPadding: f32,
        __cordl_parent_m_LabelBaseMinWidth: f32,
        __cordl_parent_m_VisualInput: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_m_Value: TValueType,
        __cordl_parent_onValidateValue: __il::Gc<crate::System::Func_2<TValueType, TValueType>>,
        __cordl_parent__dispatchMode_k__BackingField: crate::UnityEngine::UIElements::DispatchMode,
        __cordl_parent__labelElement_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_ShowMixedValue: bool,
        __cordl_parent_m_MixedValueLabel: __il::Gc<crate::UnityEngine::UIElements::Label>,
        __cordl_parent_m_SkipValidation: bool,
        __cordl_parent_m_CachedContextWidthElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent_m_CachedInspectorElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingStarted_k__BackingField: __il::Gc<crate::System::Action>,
        __cordl_parent__UnityEngine_UIElements_IEditableElement_editingEnded_k__BackingField: __il::Gc<crate::System::Action>,
    } {
        fields {
            pub m_Choices: __il::Gc<crate::System::Collections::Generic::List_1<TValueChoice>>,
            pub m_TextElement: __il::Gc<crate::UnityEngine::UIElements::TextElement>,
            pub m_ArrowElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_FormatSelectedValueCallback: __il::Gc<crate::System::Func_2<TValueChoice, __il::Gc<__il::Il2CppString>>>,
            pub m_FormatListItemCallback: __il::Gc<crate::System::Func_2<TValueChoice, __il::Gc<__il::Il2CppString>>>,
            pub createMenuCallback: __il::Gc<crate::System::Func_1<__il::Gc<crate::UnityEngine::UIElements::IGenericMenu>>>,
            pub m_AutoCloseMenu: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+BasePopupField_2+PopupTextElement")]
            pub PopupTextElement = crate::UnityEngine::UIElements::BasePopupField_2_PopupTextElement<TValueType, TValueChoice>;
        }
        methods {
            virtual(156) fn AddMenuItems(menu: __il::Gc<crate::UnityEngine::UIElements::IGenericMenu>);
            inst fn ContainsPointer(pointerId: i32) -> bool;
            virtual(155) fn GetListItemToDisplay(item: TValueType) -> __il::Gc<__il::Il2CppString>;
            virtual(154) fn GetValueToDisplay() -> __il::Gc<__il::Il2CppString>;
            ctor fn New(label: __il::Gc<__il::Il2CppString>);
            inst fn OnNavigationSubmit(evt: __il::Gc<crate::UnityEngine::UIElements::NavigationSubmitEvent>);
            inst fn OnPointerDownEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerDownEvent>);
            inst fn OnPointerMoveEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerMoveEvent>);
            inst fn OnPointerUpEvent(evt: __il::Gc<crate::UnityEngine::UIElements::PointerUpEvent>);
            inst fn ProcessPointerDown<T>(evt: __il::Gc<crate::UnityEngine::UIElements::PointerEventBase_1<T>>);
            virtual(153) fn SetValueWithoutNotify(newValue: TValueType);
            inst fn ShowMenu();
            virtual(152) fn UpdateMixedValueContent();
            inst fn _ctor(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(157) fn get_choices() -> __il::Gc<crate::System::Collections::Generic::List_1<TValueChoice>>;
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textElement() -> __il::Gc<crate::UnityEngine::UIElements::TextElement>;
            virtual(158) fn set_choices(value: __il::Gc<crate::System::Collections::Generic::List_1<TValueChoice>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+BasePopupField_2+PopupTextElement")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "BasePopupField`2/PopupTextElement", feature = "UnityEngine+UIElements+BasePopupField_2+PopupTextElement")]
    class BasePopupField_2_PopupTextElement<TValueType, TValueChoice>: crate::UnityEngine::UIElements::TextElement {
        methods {
            virtual(134) fn DoMeasure(desiredWidth: f32, widthMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode, desiredHeight: f32, heightMode: crate::UnityEngine::UIElements::VisualElement_MeasureMode) -> crate::UnityEngine::Vector2;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
