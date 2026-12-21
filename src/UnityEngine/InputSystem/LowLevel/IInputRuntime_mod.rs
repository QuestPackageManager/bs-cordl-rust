use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+IInputRuntime")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "IInputRuntime", feature = "UnityEngine+InputSystem+LowLevel+IInputRuntime")]
    interface IInputRuntime {
        methods {
            virtual(0) fn AllocateDeviceId() -> i32;
            virtual(3) fn DeviceCommand(deviceId: i32, commandPtr: __il::Gc<__il::Il2CppObject>) -> i64;
            virtual(2) fn QueueEvent(ptr: __il::Gc<__il::Il2CppObject>);
            virtual(1) fn Update(_cordl_type: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            virtual(19) fn get_currentTime() -> f64;
            virtual(20) fn get_currentTimeForFixedUpdate() -> f64;
            virtual(22) fn get_currentTimeOffsetToRealtimeSinceStartup() -> f64;
            virtual(30) fn get_isInBatchMode() -> bool;
            virtual(14) fn get_isPlayerFocused() -> bool;
            virtual(27) fn get_normalizeScrollWheelDelta() -> bool;
            virtual(6) fn get_onBeforeUpdate() -> __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType>>;
            virtual(10) fn get_onDeviceDiscovered() -> __il::Gc<crate::System::Action_2<i32, __il::Gc<__il::Il2CppString>>>;
            virtual(12) fn get_onPlayerFocusChanged() -> __il::Gc<crate::System::Action_1<bool>>;
            virtual(8) fn get_onShouldRunUpdate() -> __il::Gc<crate::System::Func_2<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, bool>>;
            virtual(15) fn get_onShutdown() -> __il::Gc<crate::System::Action>;
            virtual(4) fn get_onUpdate() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputUpdateDelegate>;
            virtual(17) fn get_pollingFrequency() -> f32;
            virtual(23) fn get_runInBackground() -> bool;
            virtual(26) fn get_screenOrientation() -> crate::UnityEngine::ScreenOrientation;
            virtual(25) fn get_screenSize() -> crate::UnityEngine::Vector2;
            virtual(29) fn get_scrollWheelDeltaPerTick() -> f32;
            virtual(21) fn get_unscaledGameTime() -> f32;
            virtual(28) fn set_normalizeScrollWheelDelta(value: bool);
            virtual(7) fn set_onBeforeUpdate(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType>>);
            virtual(11) fn set_onDeviceDiscovered(value: __il::Gc<crate::System::Action_2<i32, __il::Gc<__il::Il2CppString>>>);
            virtual(13) fn set_onPlayerFocusChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            virtual(9) fn set_onShouldRunUpdate(value: __il::Gc<crate::System::Func_2<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, bool>>);
            virtual(16) fn set_onShutdown(value: __il::Gc<crate::System::Action>);
            virtual(5) fn set_onUpdate(value: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputUpdateDelegate>);
            virtual(18) fn set_pollingFrequency(value: f32);
            virtual(24) fn set_runInBackground(value: bool);
        }
    }
}
