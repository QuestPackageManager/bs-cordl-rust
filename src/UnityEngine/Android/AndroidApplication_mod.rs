use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Android+AndroidApplication")]
cordl_type! {
    #[il2cpp("UnityEngine.Android", "AndroidApplication", feature = "UnityEngine+Android+AndroidApplication")]
    class AndroidApplication: __il::Il2CppObject {
        methods {
            static fn AcquireMainThreadSynchronizationContext();
            static fn DispatchConfigurationChanged(notifySubscribers: bool);
            static fn DispatchInsetsChanged();
            static fn GetCurrentConfiguration() -> __il::Gc<crate::UnityEngine::Android::AndroidConfiguration>;
            static fn GetCurrentInsets() -> __il::Gc<crate::UnityEngine::Android::AndroidInsets>;
            static fn SetCurrentConfiguration(config: __il::Gc<crate::UnityEngine::Android::AndroidConfiguration>);
            static fn SetCurrentInsets(insets: __il::Gc<crate::UnityEngine::Android::AndroidInsets>);
            static fn get_CurrentActivityRaw() -> crate::System::IntPtr;
            static fn get_CurrentContextRaw() -> crate::System::IntPtr;
            static fn get_UnityPlayerRaw() -> crate::System::IntPtr;
            static fn get_currentActivity() -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
            static fn get_currentContext() -> __il::Gc<crate::UnityEngine::AndroidJavaObject>;
        }
    }
}
