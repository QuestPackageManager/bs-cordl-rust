use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryUserIdCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryUserIdCommand", feature = "UnityEngine+InputSystem+LowLevel+QueryUserIdCommand")]
    struct QueryUserIdCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<520, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn idBuffer, set_idBuffer: crate::UnityEngine::InputSystem::LowLevel::QueryUserIdCommand__idBuffer_e__FixedBuffer = 0x8;
        }
        consts {
            kMaxIdLength: i32 = 256i32;
            kSize: i32 = 520i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+QueryUserIdCommand+_idBuffer_e__FixedBuffer")]
            pub _idBuffer_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::QueryUserIdCommand__idBuffer_e__FixedBuffer;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::LowLevel::QueryUserIdCommand;
            inst fn ReadId() -> __il::Gc<__il::Il2CppString>;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryUserIdCommand+_idBuffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryUserIdCommand/<idBuffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+QueryUserIdCommand+_idBuffer_e__FixedBuffer")]
    struct QueryUserIdCommand__idBuffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<511, u8>,
        }
    }
}
