use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RadioButtonGroup")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RadioButtonGroup", feature = "UnityEngine+UIElements+RadioButtonGroup")]
    class RadioButtonGroup: crate::UnityEngine::UIElements::BaseField_1<i32> {
        implements {
            crate::UnityEngine::UIElements::IGroupBox,
        }
        fields {
            pub m_RadioButtons: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::RadioButton>>>,
            pub m_RadioButtonValueChangedCallback: __il::Gc<crate::UnityEngine::UIElements::EventCallback_1<__il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>>>,
            pub m_RadioButtonContainer: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+RadioButtonGroup+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::RadioButtonGroup_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+RadioButtonGroup+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::RadioButtonGroup_UxmlTraits;
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_List_1_1(label: __il::Gc<__il::Il2CppString>, radioButtonChoices: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn RadioButtonValueChangedCallback(evt: __il::Gc<crate::UnityEngine::UIElements::ChangeEvent_1<bool>>);
            virtual(153) fn SetValueWithoutNotify(newValue: i32);
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionAdded(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionAdded";
            inst fn UnityEngine_UIElements_IGroupBox_OnOptionRemoved(option: __il::Gc<crate::UnityEngine::UIElements::IGroupBoxOption>) = "UnityEngine.UIElements.IGroupBox.OnOptionRemoved";
            inst fn UpdateRadioButtons();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_List_1_1(label: __il::Gc<__il::Il2CppString>, radioButtonChoices: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>) = ".ctor";
            inst fn get_choices() -> __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>;
            virtual(135) fn get_contentContainer() -> __il::Gc<crate::UnityEngine::UIElements::VisualElement>;
            inst fn set_choices(value: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RadioButtonGroup+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RadioButtonGroup/UxmlFactory", feature = "UnityEngine+UIElements+RadioButtonGroup+UxmlFactory")]
    class RadioButtonGroup_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::RadioButtonGroup>, __il::Gc<crate::UnityEngine::UIElements::RadioButtonGroup_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RadioButtonGroup+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RadioButtonGroup/UxmlTraits", feature = "UnityEngine+UIElements+RadioButtonGroup+UxmlTraits")]
    class RadioButtonGroup_UxmlTraits: crate::UnityEngine::UIElements::BaseFieldTraits_2<i32, __il::Gc<crate::UnityEngine::UIElements::UxmlIntAttributeDescription>> {
        fields {
            pub m_Choices: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
