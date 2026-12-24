use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRLoaderBase")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRLoaderBase", feature = "UnityEngine+XR+OpenXR+OpenXRLoaderBase")]
    class OpenXRLoaderBase: crate::UnityEngine::XR::Management::XRLoaderHelper, marker = UnityObject {
        fields {
            pub featureLoggingInfo: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_FeatureLoggingInfo>>>,
            pub _currentLoaderState_k__BackingField: crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState,
            pub validLoaderInitStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState>>,
            pub validLoaderStartStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState>>,
            pub validLoaderStopStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState>>,
            pub validLoaderDeinitStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState>>,
            pub runningStates: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState>>,
            pub currentOpenXRState: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_NativeEvent,
            pub actionSetsAttached: bool,
            pub unhandledExceptionHandler: __il::Gc<crate::System::UnhandledExceptionEventHandler>,
            pub DisableValidationChecksOnEnteringPlaymode: bool,
            pub lastPollCheckTime: f64,
        }
        consts {
            K_defaultOpenXRLoaderName: &'static str = "openxr_loader";
            LibraryName: &'static str = "UnityOpenXR";
            k_IdlePollingWaitTimeInSeconds: f64 = 0.1f64;
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRLoaderBase+FeatureLoggingInfo")]
            pub FeatureLoggingInfo = crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_FeatureLoggingInfo;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRLoaderBase+LoaderState")]
            pub LoaderState = crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState;
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRLoaderBase+ReceiveNativeEventDelegate")]
            pub ReceiveNativeEventDelegate = crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_ReceiveNativeEventDelegate;
        }
        methods {
            inst fn CreateSubsystem<TDescriptor, TSubsystem>(descriptors: __il::Gc<crate::System::Collections::Generic::List_1<TDescriptor>>, id: __il::Gc<__il::Il2CppString>);
            inst fn CreateSubsystems() -> bool;
            static fn DebugLogEnabledSpecExtensions();
            virtual(7) fn Deinitialize() -> bool;
            inst fn DestroySubsystem<T>();
            static fn ExceptionHandler(sender: __il::Gc<__il::Il2CppObject>, args: __il::Gc<crate::System::UnhandledExceptionEventArgs>);
            static fn GetLoaderPath() -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn Initialize() -> bool;
            inst fn InitializeInternal() -> bool;
            static fn Internal_BeginSession();
            static fn Internal_CreateSessionIfNeeded() -> bool;
            static fn Internal_DestroySession();
            static fn Internal_EndSession();
            static fn Internal_InitializeSession() -> bool;
            static fn Internal_IsExtensionEnabled(extensionName: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_LoadOpenXRLibrary(loaderPath: __il::Gc<__il::Il2CppArray<u8>>) -> bool;
            static fn Internal_PumpMessageLoop();
            static fn Internal_RequestEnableExtensionString(extensionString: __il::Gc<__il::Il2CppString>) -> bool;
            static fn Internal_RequestExitSession();
            static fn Internal_RequestOpenXRApiVersion(majorVersion: u32, minorVersion: u32, patchVersion: u32);
            static fn Internal_SetApplicationInfo(applicationName: __il::Gc<__il::Il2CppString>, applicationVersion: __il::Gc<__il::Il2CppString>, applicationVersionHash: u32, engineVersion: __il::Gc<__il::Il2CppString>);
            static fn Internal_SetCallbacks(callback: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_ReceiveNativeEventDelegate>);
            static fn Internal_SetSuccessfullyInitialized(value: bool);
            static fn Internal_UnloadOpenXRLibrary();
            static fn LoadOpenXRSymbols() -> bool;
            inst fn LogRequestedOpenXRFeatures();
            ctor fn New();
            static fn OnCodeUnloading();
            inst fn ProcessOpenXRMessageLoop();
            static fn ReceiveNativeEvent(e: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_NativeEvent, payload: u64);
            static fn RegisterOpenXRCallbacks();
            inst fn RequestOpenXRFeatures();
            static fn SetApplicationInfo();
            virtual(5) fn Start() -> bool;
            inst fn StartInternal() -> bool;
            inst fn StartSubsystem<T>();
            virtual(6) fn Stop() -> bool;
            inst fn StopInternal();
            inst fn StopSubsystem<T>();
            static fn StringToWCHAR_T(s: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<u8>>;
            inst fn _ctor() = ".ctor";
            static fn get_Instance() -> __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase>;
            inst fn get_currentLoaderState() -> crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState;
            inst fn get_displaySubsystem() -> __il::Gc<__il::Il2CppObject>;
            inst fn get_inputSubsystem() -> __il::Gc<crate::UnityEngine::XR::XRInputSubsystem>;
            inst fn get_isInitialized() -> bool;
            inst fn get_isStarted() -> bool;
            static fn set_Instance(value: __il::Gc<crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase>);
            inst fn set_currentLoaderState(value: crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase_LoaderState);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRLoaderBase+FeatureLoggingInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRLoaderBase/FeatureLoggingInfo", feature = "UnityEngine+XR+OpenXR+OpenXRLoaderBase+FeatureLoggingInfo")]
    class OpenXRLoaderBase_FeatureLoggingInfo: __il::Il2CppObject {
        fields {
            pub m_nameUi: __il::Gc<__il::Il2CppString>,
            pub m_version: __il::Gc<__il::Il2CppString>,
            pub m_company: __il::Gc<__il::Il2CppString>,
            pub m_openxrExtensionStrings: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(nameUi: __il::Gc<__il::Il2CppString>, version: __il::Gc<__il::Il2CppString>, company: __il::Gc<__il::Il2CppString>, extensionStrings: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(nameUi: __il::Gc<__il::Il2CppString>, version: __il::Gc<__il::Il2CppString>, company: __il::Gc<__il::Il2CppString>, extensionStrings: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRLoaderBase+LoaderState")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRLoaderBase/LoaderState")]
    enum OpenXRLoaderBase_LoaderState: i32 {
        DeinitializeAttempted = 7i32,
        InitializeAttempted = 1i32,
        Initialized = 2i32,
        StartAttempted = 3i32,
        Started = 4i32,
        StopAttempted = 5i32,
        Stopped = 6i32,
        Uninitialized = 0i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRLoaderBase+ReceiveNativeEventDelegate")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRLoaderBase/ReceiveNativeEventDelegate", feature = "UnityEngine+XR+OpenXR+OpenXRLoaderBase+ReceiveNativeEventDelegate")]
    class OpenXRLoaderBase_ReceiveNativeEventDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(e: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_NativeEvent, payload: u64, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(e: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature_NativeEvent, payload: u64);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
