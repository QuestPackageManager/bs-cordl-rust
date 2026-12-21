use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+InputSystem+LowLevel+NativeInputRuntime")]
cordl_type! {
    #[il2cpp("UnityEngine.InputSystem.LowLevel", "NativeInputRuntime", feature = "UnityEngine+InputSystem+LowLevel+NativeInputRuntime")]
    class NativeInputRuntime: __il::Il2CppObject {
        implements {
            crate::UnityEngine::InputSystem::LowLevel::IInputRuntime,
        }
        fields {
            pub m_RunInBackground: bool,
            pub m_ShutdownMethod: __il::Gc<crate::System::Action>,
            pub m_OnUpdate: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputUpdateDelegate>,
            pub m_OnBeforeUpdate: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType>>,
            pub m_OnShouldRunUpdate: __il::Gc<crate::System::Func_2<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, bool>>,
            pub m_PollingFrequency: f32,
            pub m_DidCallOnShutdown: bool,
            pub m_FocusChangedMethod: __il::Gc<crate::System::Action_1<bool>>,
        }
        methods {
            inst fn AllocateDeviceId() -> i32;
            inst fn DeviceCommand(deviceId: i32, commandPtr: __il::Gc<__il::Il2CppObject>) -> i64;
            ctor fn New();
            inst fn OnFocusChanged(focus: bool);
            inst fn OnShutdown();
            inst fn OnWantsToShutdown() -> bool;
            inst fn QueueEvent(ptr: __il::Gc<__il::Il2CppObject>);
            inst fn Update(updateType: crate::UnityEngine::InputSystem::LowLevel::InputUpdateType);
            inst fn _ctor() = ".ctor";
            inst fn get_currentTime() -> f64;
            inst fn get_currentTimeForFixedUpdate() -> f64;
            inst fn get_currentTimeOffsetToRealtimeSinceStartup() -> f64;
            inst fn get_isInBatchMode() -> bool;
            inst fn get_isPlayerFocused() -> bool;
            inst fn get_normalizeScrollWheelDelta() -> bool;
            inst fn get_onBeforeUpdate() -> __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType>>;
            inst fn get_onDeviceDiscovered() -> __il::Gc<crate::System::Action_2<i32, __il::Gc<__il::Il2CppString>>>;
            inst fn get_onPlayerFocusChanged() -> __il::Gc<crate::System::Action_1<bool>>;
            inst fn get_onShouldRunUpdate() -> __il::Gc<crate::System::Func_2<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, bool>>;
            inst fn get_onShutdown() -> __il::Gc<crate::System::Action>;
            inst fn get_onUpdate() -> __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputUpdateDelegate>;
            inst fn get_pollingFrequency() -> f32;
            inst fn get_runInBackground() -> bool;
            inst fn get_screenOrientation() -> crate::UnityEngine::ScreenOrientation;
            inst fn get_screenSize() -> crate::UnityEngine::Vector2;
            inst fn get_scrollWheelDeltaPerTick() -> f32;
            inst fn get_unscaledGameTime() -> f32;
            inst fn set_normalizeScrollWheelDelta(value: bool);
            inst fn set_onBeforeUpdate(value: __il::Gc<crate::System::Action_1<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType>>);
            inst fn set_onDeviceDiscovered(value: __il::Gc<crate::System::Action_2<i32, __il::Gc<__il::Il2CppString>>>);
            inst fn set_onPlayerFocusChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            inst fn set_onShouldRunUpdate(value: __il::Gc<crate::System::Func_2<crate::UnityEngine::InputSystem::LowLevel::InputUpdateType, bool>>);
            inst fn set_onShutdown(value: __il::Gc<crate::System::Action>);
            inst fn set_onUpdate(value: __il::Gc<crate::UnityEngine::InputSystem::LowLevel::InputUpdateDelegate>);
            inst fn set_pollingFrequency(value: f32);
            inst fn set_runInBackground(value: bool);
        }
    }
}
