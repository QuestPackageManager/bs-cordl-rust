use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+PollEventRouter")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "PollEventRouter", feature = "UnityEngine+XR+OpenXR+NativeTypes+PollEventRouter")]
    class PollEventRouter: __il::Il2CppObject {
        methods {
            static fn ClearAllState(_cordl__: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase>);
            static fn Internal_RegisterPollEventCallback(callback: crate::System::IntPtr);
            static fn Internal_UnregisterPollEventCallback();
            static fn OnXrPollEvent(eventData: __il::Gc<__il::Il2CppObject>);
            static fn RegisterNativeCallback();
            static fn TrySubscribeToAllEvents(callback: __il::Gc<crate::UnityEngine::XR::OpenXR::NativeTypes::XrPollEventCallback>) -> bool;
            static fn TrySubscribeToEventType(eventType: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, callback: __il::Gc<crate::UnityEngine::XR::OpenXR::NativeTypes::XrPollEventCallback>) -> bool;
            static fn TryUnsubscribeFromAllEvents(callback: __il::Gc<crate::UnityEngine::XR::OpenXR::NativeTypes::XrPollEventCallback>) -> bool;
            static fn TryUnsubscribeFromEventType(eventType: crate::UnityEngine::XR::OpenXR::NativeTypes::XrStructureType, callback: __il::Gc<crate::UnityEngine::XR::OpenXR::NativeTypes::XrPollEventCallback>) -> bool;
            static fn UnregisterNativeCallback();
            static fn get_numSubscribersToEventReceived() -> i32;
        }
    }
}
