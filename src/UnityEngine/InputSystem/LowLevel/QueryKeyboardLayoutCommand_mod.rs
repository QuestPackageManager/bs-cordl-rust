use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryKeyboardLayoutCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryKeyboardLayoutCommand", feature = "UnityEngine+InputSystem+LowLevel+QueryKeyboardLayoutCommand")]
    struct QueryKeyboardLayoutCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<264, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn nameBuffer, set_nameBuffer: crate::UnityEngine::InputSystem::LowLevel::QueryKeyboardLayoutCommand__nameBuffer_e__FixedBuffer = 0x8;
        }
        consts {
            kMaxNameLength: i32 = 256i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+QueryKeyboardLayoutCommand+_nameBuffer_e__FixedBuffer")]
            pub _nameBuffer_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::QueryKeyboardLayoutCommand__nameBuffer_e__FixedBuffer;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::LowLevel::QueryKeyboardLayoutCommand;
            inst fn ReadLayoutName() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteLayoutName(name: __il::Gc<__il::Il2CppString>);
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryKeyboardLayoutCommand+_nameBuffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryKeyboardLayoutCommand/<nameBuffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+QueryKeyboardLayoutCommand+_nameBuffer_e__FixedBuffer")]
    struct QueryKeyboardLayoutCommand__nameBuffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<255, u8>,
        }
    }
}
