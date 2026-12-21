use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+Users+InputUserSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.Users", "InputUserSettings", feature = "UnityEngine+InputSystem+Users+InputUserSettings")]
    class InputUserSettings: __il::Il2CppObject {
        fields {
            pub _customBindings_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _invertMouseX_k__BackingField: bool,
            pub _invertMouseY_k__BackingField: bool,
            pub _mouseSmoothing_k__BackingField: crate::System::Nullable_1<f32>,
            pub _mouseSensitivity_k__BackingField: crate::System::Nullable_1<f32>,
            pub _invertStickX_k__BackingField: bool,
            pub _invertStickY_k__BackingField: bool,
            pub _swapSticks_k__BackingField: bool,
            pub _swapBumpers_k__BackingField: bool,
            pub _swapTriggers_k__BackingField: bool,
            pub _swapDpadAndLeftStick_k__BackingField: bool,
            pub _vibrationStrength_k__BackingField: f32,
            pub m_CustomBindings: __il::Gc<__il::Il2CppString>,
        }
        methods {
            virtual(4) fn Apply(actions: __il::Gc<crate::UnityEngine::InputSystem::IInputActionCollection>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_customBindings() -> __il::Gc<__il::Il2CppString>;
            inst fn get_invertMouseX() -> bool;
            inst fn get_invertMouseY() -> bool;
            inst fn get_invertStickX() -> bool;
            inst fn get_invertStickY() -> bool;
            inst fn get_mouseSensitivity() -> crate::System::Nullable_1<f32>;
            inst fn get_mouseSmoothing() -> crate::System::Nullable_1<f32>;
            inst fn get_swapBumpers() -> bool;
            inst fn get_swapDpadAndLeftStick() -> bool;
            inst fn get_swapSticks() -> bool;
            inst fn get_swapTriggers() -> bool;
            inst fn get_vibrationStrength() -> f32;
            inst fn set_customBindings(value: __il::Gc<__il::Il2CppString>);
            inst fn set_invertMouseX(value: bool);
            inst fn set_invertMouseY(value: bool);
            inst fn set_invertStickX(value: bool);
            inst fn set_invertStickY(value: bool);
            inst fn set_mouseSensitivity(value: crate::System::Nullable_1<f32>);
            inst fn set_mouseSmoothing(value: crate::System::Nullable_1<f32>);
            inst fn set_swapBumpers(value: bool);
            inst fn set_swapDpadAndLeftStick(value: bool);
            inst fn set_swapSticks(value: bool);
            inst fn set_swapTriggers(value: bool);
            inst fn set_vibrationStrength(value: f32);
        }
    }
}
