use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DpadControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DpadControl", feature = "UnityEngine+InputSystem+Controls+DpadControl")]
    class DpadControl: crate::UnityEngine::InputSystem::Controls::Vector2Control {
        fields {
            pub _up_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _down_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _left_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
            pub _right_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>,
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+Controls+DpadControl+ButtonBits")]
            pub ButtonBits = crate::UnityEngine::InputSystem::Controls::DpadControl_ButtonBits;
            #[cfg(feature = "UnityEngine+InputSystem+Controls+DpadControl+DpadAxisControl")]
            pub DpadAxisControl = crate::UnityEngine::InputSystem::Controls::DpadControl_DpadAxisControl;
        }
        methods {
            virtual(13) fn FinishSetup();
            static fn MakeDpadVector__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool0(up: bool, down: bool, left: bool, right: bool, normalize: bool) -> crate::UnityEngine::Vector2 = "MakeDpadVector";
            static fn MakeDpadVector_f32_f32_f32_f32_1(up: f32, down: f32, left: f32, right: f32) -> crate::UnityEngine::Vector2 = "MakeDpadVector";
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> crate::UnityEngine::Vector2;
            virtual(18) fn WriteValueIntoState(value: crate::UnityEngine::Vector2, statePtr: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_down() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_left() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_right() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn get_up() -> __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>;
            inst fn set_down(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_left(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_right(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
            inst fn set_up(value: __il::Gc<crate::UnityEngine::InputSystem::Controls::ButtonControl>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DpadControl+ButtonBits")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DpadControl/ButtonBits")]
    enum DpadControl_ButtonBits: i32 {
        Down = 1i32,
        Left = 2i32,
        Right = 3i32,
        Up = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Controls+DpadControl+DpadAxisControl")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Controls", "DpadControl/DpadAxisControl", feature = "UnityEngine+InputSystem+Controls+DpadControl+DpadAxisControl")]
    class DpadControl_DpadAxisControl: crate::UnityEngine::InputSystem::Controls::AxisControl, fields_at = 0x12c {
        fields {
            pub _component_k__BackingField: i32,
        }
        methods {
            virtual(13) fn FinishSetup();
            ctor fn New();
            virtual(17) fn ReadUnprocessedValueFromState(statePtr: __il::Gc<__il::Il2CppObject>) -> f32;
            inst fn _ctor() = ".ctor";
            inst fn get_component() -> i32;
            inst fn set_component(value: i32);
        }
    }
}
