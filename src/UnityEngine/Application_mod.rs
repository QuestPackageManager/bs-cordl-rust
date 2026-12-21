use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Application")]
cordl_type! {
    #[il2cpp("UnityEngine", "Application", feature = "UnityEngine+Application")]
    class Application: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+Application+LogCallback")]
            pub LogCallback = crate::UnityEngine::Application_LogCallback;
            #[cfg(feature = "UnityEngine+Application+LowMemoryCallback")]
            pub LowMemoryCallback = crate::UnityEngine::Application_LowMemoryCallback;
            #[cfg(feature = "UnityEngine+Application+MemoryUsageChangedCallback")]
            pub MemoryUsageChangedCallback = crate::UnityEngine::Application_MemoryUsageChangedCallback;
        }
        methods {
            static fn CallLogCallback(logString: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType, invokedOnMainThread: bool);
            static fn CallLowMemory(usage: crate::UnityEngine::ApplicationMemoryUsage);
            static fn CanStreamedLevelBeLoaded_Il2CppString1(levelName: __il::Gc<__il::Il2CppString>) -> bool = "CanStreamedLevelBeLoaded";
            static fn CanStreamedLevelBeLoaded_Injected(levelName: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>) -> bool;
            static fn CanStreamedLevelBeLoaded_i32_0(levelIndex: i32) -> bool = "CanStreamedLevelBeLoaded";
            static fn HasLogCallback() -> bool;
            static fn Internal_ApplicationQuit();
            static fn Internal_ApplicationUnload();
            static fn Internal_ApplicationWantsToQuit() -> bool;
            static fn Internal_InitializeExitCancellationToken();
            static fn Internal_RaiseExitCancellationToken();
            static fn InvokeDeepLinkActivated(url: __il::Gc<__il::Il2CppString>);
            static fn InvokeFocusChanged(focus: bool);
            static fn InvokeOnBeforeRender();
            static fn OpenURL(url: __il::Gc<__il::Il2CppString>);
            static fn OpenURL_Injected(url: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn Quit_1() = "Quit";
            static fn Quit_i32_0(exitCode: i32) = "Quit";
            static fn SetLogCallbackDefined(defined: bool);
            static fn add_focusChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            static fn add_logMessageReceived(value: __il::Gc<crate::UnityEngine::Application_LogCallback>);
            static fn add_logMessageReceivedThreaded(value: __il::Gc<crate::UnityEngine::Application_LogCallback>);
            static fn add_onBeforeRender(value: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            static fn add_quitting(value: __il::Gc<crate::System::Action>);
            static fn add_wantsToQuit(value: __il::Gc<crate::System::Func_1<bool>>);
            static fn get_backgroundLoadingPriority() -> crate::UnityEngine::ThreadPriority;
            static fn get_buildGUID() -> __il::Gc<__il::Il2CppString>;
            static fn get_buildGUID_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_companyName() -> __il::Gc<__il::Il2CppString>;
            static fn get_companyName_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_dataPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_dataPath_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_identifier() -> __il::Gc<__il::Il2CppString>;
            static fn get_identifier_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_installMode() -> crate::UnityEngine::ApplicationInstallMode;
            static fn get_installerName() -> __il::Gc<__il::Il2CppString>;
            static fn get_installerName_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_internetReachability() -> crate::UnityEngine::NetworkReachability;
            static fn get_isBatchMode() -> bool;
            static fn get_isConsolePlatform() -> bool;
            static fn get_isEditor() -> bool;
            static fn get_isFocused() -> bool;
            static fn get_isMobilePlatform() -> bool;
            static fn get_isPlaying() -> bool;
            static fn get_persistentDataPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_persistentDataPath_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_platform() -> crate::UnityEngine::RuntimePlatform;
            static fn get_productName() -> __il::Gc<__il::Il2CppString>;
            static fn get_productName_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_runInBackground() -> bool;
            static fn get_sandboxType() -> crate::UnityEngine::ApplicationSandboxType;
            static fn get_streamingAssetsPath() -> __il::Gc<__il::Il2CppString>;
            static fn get_streamingAssetsPath_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_systemLanguage() -> crate::UnityEngine::SystemLanguage;
            static fn get_targetFrameRate() -> i32;
            static fn get_temporaryCachePath() -> __il::Gc<__il::Il2CppString>;
            static fn get_temporaryCachePath_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_unityVersion() -> __il::Gc<__il::Il2CppString>;
            static fn get_unityVersionMaj() -> i32;
            static fn get_unityVersionVer() -> i32;
            static fn get_unityVersion_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn get_version() -> __il::Gc<__il::Il2CppString>;
            static fn get_version_Injected(ret: __il::ByRefMut<crate::UnityEngine::Bindings::ManagedSpanWrapper>);
            static fn remove_focusChanged(value: __il::Gc<crate::System::Action_1<bool>>);
            static fn remove_logMessageReceived(value: __il::Gc<crate::UnityEngine::Application_LogCallback>);
            static fn remove_logMessageReceivedThreaded(value: __il::Gc<crate::UnityEngine::Application_LogCallback>);
            static fn remove_onBeforeRender(value: __il::Gc<crate::UnityEngine::Events::UnityAction>);
            static fn remove_quitting(value: __il::Gc<crate::System::Action>);
            static fn remove_wantsToQuit(value: __il::Gc<crate::System::Func_1<bool>>);
            static fn set_backgroundLoadingPriority(value: crate::UnityEngine::ThreadPriority);
            static fn set_runInBackground(value: bool);
            static fn set_targetFrameRate(value: i32);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Application+LogCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "Application/LogCallback", feature = "UnityEngine+Application+LogCallback")]
    class Application_LogCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(condition: __il::Gc<__il::Il2CppString>, stackTrace: __il::Gc<__il::Il2CppString>, _cordl_type: crate::UnityEngine::LogType);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Application+LowMemoryCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "Application/LowMemoryCallback", feature = "UnityEngine+Application+LowMemoryCallback")]
    class Application_LowMemoryCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke();
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Application+MemoryUsageChangedCallback")]
cordl_type! {
    #[il2cpp("UnityEngine", "Application/MemoryUsageChangedCallback", feature = "UnityEngine+Application+MemoryUsageChangedCallback")]
    class Application_MemoryUsageChangedCallback: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(usage: __il::ByRef<crate::UnityEngine::ApplicationMemoryUsageChange>);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
