use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+InputDevices")]
cordl_type! {
    #[il2cpp("UnityEngine.XR", "InputDevices", feature = "UnityEngine+XR+InputDevices")]
    class InputDevices: __il::Il2CppObject {
        methods {
            static fn GetDeviceAtXRNode(node: crate::UnityEngine::XR::XRNode) -> crate::UnityEngine::XR::InputDevice;
            static fn GetDeviceCharacteristics(deviceId: u64) -> crate::UnityEngine::XR::InputDeviceCharacteristics;
            static fn GetDeviceManufacturer(deviceId: u64) -> __il::Gc<__il::Il2CppString>;
            static fn GetDeviceManufacturer_Injected(deviceId: u64, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn GetDeviceName(deviceId: u64) -> __il::Gc<__il::Il2CppString>;
            static fn GetDeviceName_Injected(deviceId: u64, ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn InvokeConnectionEvent(deviceId: u64, change: crate::UnityEngine::XR::ConnectionChangeType);
            static fn IsDeviceValid(deviceId: u64) -> bool;
            static fn SendHapticImpulse(deviceId: u64, channel: u32, amplitude: f32, duration: f32) -> bool;
            static fn StopHaptics(deviceId: u64);
        }
    }
}
