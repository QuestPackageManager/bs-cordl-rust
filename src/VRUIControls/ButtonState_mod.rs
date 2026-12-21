use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_VRUIControls+ButtonState")]
cordl_type! {
    #[il2cpp("VRUIControls", "ButtonState", feature = "VRUIControls+ButtonState")]
    class ButtonState: __il::Il2CppObject {
        fields {
            pub _button: crate::UnityEngine::EventSystems::PointerEventData_InputButton,
            pub _eventData: __il::Gc<crate::VRUIControls::MouseButtonEventData>,
            pub _pressedValue: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_button() -> crate::UnityEngine::EventSystems::PointerEventData_InputButton;
            inst fn get_eventData() -> __il::Gc<crate::VRUIControls::MouseButtonEventData>;
            inst fn get_pressedValue() -> f32;
            inst fn set_button(value: crate::UnityEngine::EventSystems::PointerEventData_InputButton);
            inst fn set_eventData(value: __il::Gc<crate::VRUIControls::MouseButtonEventData>);
            inst fn set_pressedValue(value: f32);
        }
    }
}
