use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryPairedUserAccountCommand", feature = "UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand")]
    struct QueryPairedUserAccountCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1040, u64>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn handle, set_handle: u64 = 0x8;
            safe fn nameBuffer, set_nameBuffer: crate::UnityEngine::InputSystem::LowLevel::QueryPairedUserAccountCommand__nameBuffer_e__FixedBuffer = 0x10;
            safe fn idBuffer, set_idBuffer: crate::UnityEngine::InputSystem::LowLevel::QueryPairedUserAccountCommand__idBuffer_e__FixedBuffer = 0x210;
        }
        consts {
            kMaxIdLength: i32 = 256i32;
            kMaxNameLength: i32 = 256i32;
            kSize: i32 = 1040i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+Result")]
            pub Result = crate::UnityEngine::InputSystem::LowLevel::QueryPairedUserAccountCommand_Result;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+_idBuffer_e__FixedBuffer")]
            pub _idBuffer_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::QueryPairedUserAccountCommand__idBuffer_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+_nameBuffer_e__FixedBuffer")]
            pub _nameBuffer_e__FixedBuffer = crate::UnityEngine::InputSystem::LowLevel::QueryPairedUserAccountCommand__nameBuffer_e__FixedBuffer;
        }
        methods {
            static fn Create() -> crate::UnityEngine::InputSystem::LowLevel::QueryPairedUserAccountCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_id() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn set_id(value: __il::Gc<__il::Il2CppString>);
            inst fn set_name(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+Result"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryPairedUserAccountCommand/Result")]
    enum QueryPairedUserAccountCommand_Result: i64 {
        DevicePairedToUserAccount = 2i64,
        UserAccountSelectionInProgress = 4i64,
        UserAccountSelectionComplete = 8i64,
        UserAccountSelectionCanceled = 16i64,
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+_idBuffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryPairedUserAccountCommand/<idBuffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+_idBuffer_e__FixedBuffer")]
    struct QueryPairedUserAccountCommand__idBuffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<511, u8>,
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+_nameBuffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "QueryPairedUserAccountCommand/<nameBuffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+LowLevel+QueryPairedUserAccountCommand+_nameBuffer_e__FixedBuffer")]
    struct QueryPairedUserAccountCommand__nameBuffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<511, u8>,
        }
    }
}
