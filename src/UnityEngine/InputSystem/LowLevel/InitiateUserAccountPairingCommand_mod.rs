use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InitiateUserAccountPairingCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InitiateUserAccountPairingCommand", feature = "UnityEngine+InputSystem+LowLevel+InitiateUserAccountPairingCommand")]
    struct InitiateUserAccountPairingCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
        }
        consts {
            kSize: i32 = 8i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+InitiateUserAccountPairingCommand+Result")]
            pub Result = crate::UnityEngine::InputSystem::LowLevel::InitiateUserAccountPairingCommand_Result;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::LowLevel::InitiateUserAccountPairingCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InitiateUserAccountPairingCommand+Result"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InitiateUserAccountPairingCommand/Result")]
    enum InitiateUserAccountPairingCommand_Result: i32 {
        SuccessfullyInitiated = 1i32,
        ErrorAlreadyInProgress = -2i32,
        ErrorNotSupported = -1i32,
    }
}
