use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+KeyboardState")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "KeyboardState", feature = "UnityEngine+InputSystem+LowLevel+KeyboardState")]
    struct KeyboardState {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputStateTypeInfo,
        }
        fields {
            pub keys: crate::UnityEngine::InputSystem::LowLevel::KeyboardState__keys_e__FixedBuffer,
        }
        consts {
            kSizeInBits: i32 = 126i32;
            kSizeInBytes: i32 = 16i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+KeyboardState+_keys_e__FixedBuffer")]
            pub _keys_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::KeyboardState__keys_e__FixedBuffer;
        }
        methods {
            inst fn Get(key: crate::UnityEngine::InputSystem::Key) -> bool;
            inst fn Press(key: crate::UnityEngine::InputSystem::Key);
            inst fn Release(key: crate::UnityEngine::InputSystem::Key);
            inst fn Set(key: crate::UnityEngine::InputSystem::Key, state: bool);
            inst fn _ctor_Il2CppArray0(pressedKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Key>>) = ".ctor";
            inst fn _ctor__cordl_bool_Il2CppArray1(IMESelected: bool, pressedKeys: __il::Gc<__il::Il2CppArray<crate::UnityEngine::InputSystem::Key>>) = ".ctor";
            static fn get_Format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_format() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+KeyboardState+_keys_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "KeyboardState/<keys>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+KeyboardState+_keys_e__FixedBuffer")]
    struct KeyboardState__keys_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<15, u8>,
        }
    }
}
