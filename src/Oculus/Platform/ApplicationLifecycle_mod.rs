use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+ApplicationLifecycle")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "ApplicationLifecycle", feature = "Oculus+Platform+ApplicationLifecycle")]
    class ApplicationLifecycle: __il::Il2CppObject {
        methods {
            static fn GetLaunchDetails() -> __il::Gc<crate::Oculus::Platform::Models::LaunchDetails>;
            static fn LogDeeplinkResult(trackingID: __il::Gc<__il::Il2CppString>, result: crate::Oculus::Platform::LaunchResult);
            static fn SetLaunchIntentChangedNotificationCallback(callback: __il::Gc<crate::Oculus::Platform::Message_1_Callback<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
