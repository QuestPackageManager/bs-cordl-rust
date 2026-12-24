use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_StepValuePicker")]
cordl_type! {
    #[il2cpp("", "StepValuePicker", feature = "StepValuePicker")]
    class StepValuePicker: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _decButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _incButton: __il::Gc<crate::UnityEngine::UI::Button>,
            pub _valueText: __il::Gc<crate::TMPro::TextMeshProUGUI>,
            pub decButtonWasPressedEvent: __il::Gc<crate::System::Action>,
            pub incButtonWasPressedEvent: __il::Gc<crate::System::Action>,
        }
        methods {
            inst fn DecButtonPressed();
            inst fn IncButtonPressed();
            ctor fn New();
            inst fn OnDisable();
            virtual(4) fn OnEnable();
            inst fn _ctor() = ".ctor";
            inst fn add_decButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_incButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_decButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_incButtonWasPressedEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_decButtonInteractable(value: bool);
            inst fn set_incButtonInteractable(value: bool);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
