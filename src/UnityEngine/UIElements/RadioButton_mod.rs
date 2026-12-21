use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RadioButton")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RadioButton", feature = "UnityEngine+UIElements+RadioButton")]
    class RadioButton: crate::UnityEngine::UIElements::BaseBoolField {
        implements {
            crate::UnityEngine::UIElements::IGroupBoxOption,
        }
        fields {
            pub m_CheckmarkBackground: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+RadioButton+UxmlFactory")]
            pub UxmlFactory = crate::UnityEngine::UIElements::RadioButton_UxmlFactory;
            #[cfg(feature = "UnityEngine+UIElements+RadioButton+UxmlTraits")]
            pub UxmlTraits = crate::UnityEngine::UIElements::RadioButton_UxmlTraits;
        }
        methods {
            virtual(160) fn InitLabel();
            ctor fn New_0();
            ctor fn New_Il2CppString1(label: __il::Gc<__il::Il2CppString>);
            inst fn OnOptionAttachToPanel(evt: __il::Gc<crate::UnityEngine::UIElements::AttachToPanelEvent>);
            inst fn OnOptionDetachFromPanel(evt: __il::Gc<crate::UnityEngine::UIElements::DetachFromPanelEvent>);
            virtual(159) fn SetValueWithoutNotify(newValue: bool);
            virtual(161) fn ToggleValue();
            inst fn UnityEngine_UIElements_IGroupBoxOption_SetSelected(selected: bool) = "UnityEngine.UIElements.IGroupBoxOption.SetSelected";
            inst fn UpdateCheckmark();
            virtual(158) fn UpdateMixedValueContent();
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString1(label: __il::Gc<__il::Il2CppString>) = ".ctor";
            virtual(148) fn get_value() -> bool;
            virtual(149) fn set_value(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RadioButton+UxmlFactory")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RadioButton/UxmlFactory", feature = "UnityEngine+UIElements+RadioButton+UxmlFactory")]
    class RadioButton_UxmlFactory: crate::UnityEngine::UIElements::UxmlFactory_2<__il::Gc<crate::UnityEngine::UIElements::RadioButton>, __il::Gc<crate::UnityEngine::UIElements::RadioButton_UxmlTraits>> {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+RadioButton+UxmlTraits")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "RadioButton/UxmlTraits", feature = "UnityEngine+UIElements+RadioButton+UxmlTraits")]
    class RadioButton_UxmlTraits: crate::UnityEngine::UIElements::BaseFieldTraits_2<bool, __il::Gc<crate::UnityEngine::UIElements::UxmlBoolAttributeDescription>> {
        fields {
            pub m_Text: __il::Gc<crate::UnityEngine::UIElements::UxmlStringAttributeDescription>,
        }
        methods {
            virtual(4) fn Init(ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, bag: __il::Gc<crate::UnityEngine::UIElements::IUxmlAttributes>, cc: crate::UnityEngine::UIElements::CreationContext);
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
