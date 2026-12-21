use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngineInternal+Input+NativeInputSystem")]
cordl_type! {
    #[il2cpp("UnityEngineInternal.Input", "NativeInputSystem", feature = "UnityEngineInternal+Input+NativeInputSystem")]
    class NativeInputSystem: __il::Il2CppObject {
        methods {
            static fn AllocateDeviceId() -> i32;
            static fn GetPollingFrequency() -> f32;
            static fn GetScrollWheelDeltaPerTick() -> f32;
            static fn IOCTL(deviceId: i32, code: i32, data: crate::System::IntPtr, sizeInBytes: i32) -> i64;
            static fn NotifyBeforeUpdate(updateType: crate::UnityEngineInternal::Input::NativeInputUpdateType);
            static fn NotifyDeviceDiscovered(deviceId: i32, deviceDescriptor: __il::Gc<__il::Il2CppString>);
            static fn NotifyUpdate(updateType: crate::UnityEngineInternal::Input::NativeInputUpdateType, eventBuffer: crate::System::IntPtr);
            static fn QueueInputEvent(inputEvent: crate::System::IntPtr);
            static fn SetPollingFrequency(hertz: f32);
            static fn ShouldRunUpdate(updateType: crate::UnityEngineInternal::Input::NativeInputUpdateType, retval: __il::ByRefMut<bool>);
            static fn Update(updateType: crate::UnityEngineInternal::Input::NativeInputUpdateType);
            static fn get_currentTime() -> f64;
            static fn get_currentTimeOffsetToRealtimeSinceStartup() -> f64;
            static fn get_normalizeScrollWheelDelta() -> bool;
            static fn get_onDeviceDiscovered() -> __il::Gc<crate::System::Action_2<i32, __il::Gc<__il::Il2CppString>>>;
            static fn set_hasDeviceDiscoveredCallback(value: bool);
            static fn set_normalizeScrollWheelDelta(value: bool);
            static fn set_onDeviceDiscovered(value: __il::Gc<crate::System::Action_2<i32, __il::Gc<__il::Il2CppString>>>);
        }
    }
}
