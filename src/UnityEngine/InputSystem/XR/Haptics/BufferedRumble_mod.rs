use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+XR+Haptics+BufferedRumble")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.XR.Haptics", "BufferedRumble", feature = "UnityEngine+InputSystem+XR+Haptics+BufferedRumble")]
    struct BufferedRumble {
        fields {
            pub _capabilities_k__BackingField: crate::UnityEngine::InputSystem::XR::Haptics::HapticCapabilities,
            pub _device_k__BackingField: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>,
        }
        methods {
            inst fn EnqueueRumble(samples: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn _ctor(device: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>) = ".ctor";
            inst fn get_capabilities() -> crate::UnityEngine::InputSystem::XR::Haptics::HapticCapabilities;
            inst fn get_device() -> __il::Gc<crate::UnityEngine::InputSystem::InputDevice>;
            inst fn set_capabilities(value: crate::UnityEngine::InputSystem::XR::Haptics::HapticCapabilities);
            inst fn set_device(value: __il::Gc<crate::UnityEngine::InputSystem::InputDevice>);
        }
    }
}
