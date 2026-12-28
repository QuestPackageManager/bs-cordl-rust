use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+SendBufferedHapticCommand")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "SendBufferedHapticCommand", feature = "UnityEngine+InputSystem+XR+Haptics+SendBufferedHapticCommand")]
    struct SendBufferedHapticCommand, default = zeroed {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputDeviceCommandInfo,
        }
        fields {
            __cordl_padding: crate::__cordl::Padding<1040, u32>,
        }
        accessors {
            safe fn baseCommand, set_baseCommand: crate::UnityEngine::InputSystem::LowLevel::InputDeviceCommand = 0x0;
            safe fn channel, set_channel: i32 = 0x8;
            safe fn bufferSize, set_bufferSize: i32 = 0xc;
            safe fn buffer, set_buffer: crate::UnityEngine::InputSystem::XR::Haptics::SendBufferedHapticCommand__buffer_e__FixedBuffer = 0x10;
        }
        consts {
            kMaxHapticBufferSize: i32 = 1024i32;
            kSize: i32 = 1040i32;
        }
        types {
            #[cfg(feature = "UnityEngine+InputSystem+XR+Haptics+SendBufferedHapticCommand+_buffer_e__FixedBuffer")]
            pub _buffer_e__FixedBuffer = crate::UnityEngine::InputSystem::XR::Haptics::SendBufferedHapticCommand__buffer_e__FixedBuffer;
        }
        methods {
            static fn Create(rumbleBuffer: __il::Gc<__il::Il2CppArray<u8>>) -> crate::UnityEngine::InputSystem::XR::Haptics::SendBufferedHapticCommand;
            static fn get_Type() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
            inst fn get_typeStatic() -> crate::UnityEngine::InputSystem::Utilities::FourCC;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+SendBufferedHapticCommand+_buffer_e__FixedBuffer"
)]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "SendBufferedHapticCommand/<buffer>e__FixedBuffer", feature = "UnityEngine+InputSystem+XR+Haptics+SendBufferedHapticCommand+_buffer_e__FixedBuffer")]
    struct SendBufferedHapticCommand__buffer_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: u8,
            __cordl_padding: crate::__cordl::Padding<1023, u8>,
        }
    }
}
