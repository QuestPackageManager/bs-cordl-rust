use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryKeyNameCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryKeyNameCommand", feature = "UnityEngine+InputSystem+LowLevel+QueryKeyNameCommand")]
    struct QueryKeyNameCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<268, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn scanOrKeyCode, set_scanOrKeyCode: i32 = 0x8;
            safe fn nameBuffer, set_nameBuffer: crate::UnityEngine::InputSystem::LowLevel::QueryKeyNameCommand__nameBuffer_e__FixedBuffer = 0xc;
        }
        consts {
            kMaxNameLength: i32 = 256i32;
            kSize: i32 = 268i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+QueryKeyNameCommand+_nameBuffer_e__FixedBuffer")]
            pub _nameBuffer_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::QueryKeyNameCommand__nameBuffer_e__FixedBuffer;
        }
        methods {
            static fn Create(key: crate::UnityEngine::InputSystem::Key) -> crate::UnityEngine::InputSystem::LowLevel::QueryKeyNameCommand;
            inst fn ReadKeyName() -> __il::Gc<__il::Il2CppString>;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryKeyNameCommand+_nameBuffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryKeyNameCommand/<nameBuffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+QueryKeyNameCommand+_nameBuffer_e__FixedBuffer")]
    struct QueryKeyNameCommand__nameBuffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<255, u8>,
        }
    }
}
