use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputDevice")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputDevice", feature = "UnityEngine+XR+InputDevice")]
    struct InputDevice {
        implements {
            crate::System::IEquatable_1<crate::UnityEngine::XR::InputDevice>,
        }
        fields {
            pub m_DeviceId: u64,
            pub m_Initialized: bool,
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_InputDevice1(other: crate::UnityEngine::XR::InputDevice) -> bool = "Equals";
            virtual(2) fn GetHashCode() -> i32;
            inst fn IsValidId() -> bool;
            inst fn SendHapticImpulse(channel: u32, amplitude: f32, duration: f32) -> bool;
            inst fn StopHaptics();
            inst fn TryGetFeatureValue(usage: crate::UnityEngine::XR::InputFeatureUsage_1<crate::UnityEngine::XR::InputTrackingState>, value: __il::ByRefMut<crate::UnityEngine::XR::InputTrackingState>) -> bool;
            inst fn _ctor(deviceId: u64) = ".ctor";
            inst fn get_characteristics() -> crate::UnityEngine::XR::InputDeviceCharacteristics;
            inst fn get_deviceId() -> u64;
            inst fn get_isValid() -> bool;
            inst fn get_manufacturer() -> __il::Gc<__il::Il2CppString>;
            inst fn get_name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
