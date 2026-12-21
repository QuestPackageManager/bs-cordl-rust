use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Joystick")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem", "Joystick", feature = "UnityEngine+InputSystem+Joystick")]
    class Joystick: crate::UnityEngine::InputSystem::InputDevice {
        fields {
            pub _trigger_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _stick_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>,
            pub _twist_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>,
            pub _hatswitch_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>,
        }
        methods {
            virtual(13) fn FinishSetup();
            virtual(17) fn MakeCurrent();
            ctor fn New();
            virtual(18) fn OnAdded();
            virtual(19) fn OnRemoved();
            inst fn _ctor() = ".ctor";
            static fn get_all() -> crate::UnityEngine::InputSystem::Utilities::ReadOnlyArray_1<__il::Gc<crate::UnityEngine::InputSystem::Joystick>>;
            static fn get_current() -> __il::Gc<crate::UnityEngine::InputSystem::Joystick>;
            inst fn get_hatswitch() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>;
            inst fn get_stick() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>;
            inst fn get_trigger() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_twist() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>;
            static fn set_current(value: __il::Gc<crate::UnityEngine::InputSystem::Joystick>);
            inst fn set_hatswitch(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::Vector2Control>);
            inst fn set_stick(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::StickControl>);
            inst fn set_trigger(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_twist(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::AxisControl>);
        }
    }
}
