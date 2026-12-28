use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+InputDeviceCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "InputDeviceCommand", feature = "UnityEngine+InputSystem+LowLevel+InputDeviceCommand")]
    struct InputDeviceCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<8, u32>,
        }
        accessors {
            safe fn _cordl_type, set__cordl_type: crate::UnityEngine::InputSystem::Utilities::FourCC = 0x0;
            safe fn sizeInBytes, set_sizeInBytes: i32 = 0x4;
        }
        consts {
            BaseCommandSize: i32 = 8i32;
            GenericFailure: i64 = -1i64;
            GenericSuccess: i64 = 1i64;
            kBaseCommandSize: i32 = 8i32;
        }
        methods {
            static fn AllocateNative(_cordl_type: crate::UnityEngine::InputSystem::Utilities::FourCC, payloadSize: i32) -> crate::Unity::Collections::NativeArray_1<u8>;
            inst fn _ctor(_cordl_type: crate::UnityEngine::InputSystem::Utilities::FourCC, sizeInBytes: i32) = ".ctor";
            inst fn get_payloadPtr() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_payloadSizeInBytes() -> i32;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
