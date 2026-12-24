use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRGeneralSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRGeneralSettings", feature = "UnityEngine+XR+Management+XRGeneralSettings")]
    class XRGeneralSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_LoaderManagerInstance: __il::Gc<crate::UnityEngine::XR::Management::XRManagerSettings>,
            pub m_InitManagerOnStart: bool,
            pub m_XRManager: __il::Gc<crate::UnityEngine::XR::Management::XRManagerSettings>,
            pub m_ProviderIntialized: bool,
            pub m_ProviderStarted: bool,
        }
        methods {
            static fn AttemptInitializeXRSDKOnLoad();
            static fn AttemptStartXRSDKOnBeforeSplashScreen();
            inst fn Awake();
            inst fn DeInitXRSDK();
            inst fn InitXRSDK();
            ctor fn New();
            inst fn OnDestroy();
            static fn Quit();
            inst fn Start();
            inst fn StartXRSDK();
            inst fn StopXRSDK();
            inst fn _ctor() = ".ctor";
            inst fn get_AssignedSettings() -> __il::Gc<crate::UnityEngine::XR::Management::XRManagerSettings>;
            inst fn get_InitManagerOnStart() -> bool;
            static fn get_Instance() -> __il::Gc<crate::UnityEngine::XR::Management::XRGeneralSettings>;
            inst fn get_Manager() -> __il::Gc<crate::UnityEngine::XR::Management::XRManagerSettings>;
            inst fn set_Manager(value: __il::Gc<crate::UnityEngine::XR::Management::XRManagerSettings>);
        }
    }
}
