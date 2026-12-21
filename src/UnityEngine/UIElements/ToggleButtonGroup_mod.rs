use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ToggleButtonGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ToggleButtonGroup", feature = "UnityEngine+UIElements+ToggleButtonGroup")]
    class ToggleButtonGroup: crate::UnityEngine::UIElements::BaseField_1<crate::UnityEngine::UIElements::ToggleButtonGroupState> {
        fields {
            pub m_ButtonGroupContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_Buttons: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::Button>>>,
            pub m_EmptyLabel: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_IsMultipleSelection: bool,
            pub m_AllowEmptySelection: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+ToggleButtonGroup+ButtonGroupContainer")]
            pub ButtonGroupContainer = crate::UnityEngine::UIElements::ToggleButtonGroup_ButtonGroupContainer;
            #[cfg(feature = "UnityEngine+UIElements+ToggleButtonGroup+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::ToggleButtonGroup_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+ToggleButtonGroup+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::ToggleButtonGroup_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_ToggleButtonGroupState2(label: __il::Gc<__il::Il2CppString>, toggleButtonGroupState: crate::UnityEngine::UIElements::ToggleButtonGroupState);
            inst fn OnButtonGroupContainerElementAdded(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn OnButtonGroupContainerElementRemoved(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn OnOptionChange(evt: __il::Gc<crate::UnityEngine::UIElements::EventBase>);
            virtual(135) fn OnViewDataReady();
            virtual(159) fn SetValueWithoutNotify(newValue: crate::UnityEngine::UIElements::ToggleButtonGroupState);
            inst fn UpdateButtonStates(options: crate::UnityEngine::UIElements::ToggleButtonGroupState);
            inst fn UpdateButtonsStyling();
            virtual(158) fn UpdateMixedValueContent();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_ToggleButtonGroupState2(label: __il::Gc<__il::Il2CppString>, toggleButtonGroupState: crate::UnityEngine::UIElements::ToggleButtonGroupState) = ".ctor";
            inst fn get_allowEmptySelection() -> bool;
            virtual(138) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn get_isMultipleSelection() -> bool;
            inst fn set_allowEmptySelection(value: bool);
            inst fn set_isMultipleSelection(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ToggleButtonGroup+ButtonGroupContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ToggleButtonGroup/ButtonGroupContainer", feature = "UnityEngine+UIElements+ToggleButtonGroup+ButtonGroupContainer")]
    class ToggleButtonGroup_ButtonGroupContainer: crate::UnityEngine::UIElements::VisualElement {
        fields {
            pub m_Group: __il::Gc<crate::UnityEngine::UIElements::ToggleButtonGroup>,
        }
        methods {
            ctor fn New(group: __il::Gc<crate::UnityEngine::UIElements::ToggleButtonGroup>);
            virtual(139) fn OnChildAdded(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            virtual(140) fn OnChildRemoved(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn _ctor(group: __il::Gc<crate::UnityEngine::UIElements::ToggleButtonGroup>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ToggleButtonGroup+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ToggleButtonGroup/UxmlFactory", feature = "UnityEngine+UIElements+ToggleButtonGroup+UxmlFactory")]
    class ToggleButtonGroup_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::ToggleButtonGroup>, __il::Gc<crate::UnityEngine::UIElements::ToggleButtonGroup_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ToggleButtonGroup+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ToggleButtonGroup/UxmlTraits", feature = "UnityEngine+UIElements+ToggleButtonGroup+UxmlTraits")]
    class ToggleButtonGroup_UxmlTraits: crate::UnityEngine::UIElements::BaseField_1_UxmlTraits<crate::UnityEngine::UIElements::ToggleButtonGroupState> {
        fields {
            pub m_IsMultipleSelection: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
            pub m_AllowEmptySelection: __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
