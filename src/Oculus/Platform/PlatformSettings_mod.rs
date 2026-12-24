use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Oculus+Platform+PlatformSettings")]
cordl_type! {
    #[il2cpp("Oculus.Platform", "PlatformSettings", feature = "Oculus+Platform+PlatformSettings")]
    class PlatformSettings: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub ovrAppID: __il::Gc<__il::Il2CppString>,
            pub ovrMobileAppID: __il::Gc<__il::Il2CppString>,
            pub ovrUseMobileAppIDInEditor: bool,
            pub ovrUseStandalonePlatform: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            static fn get_AppID() -> __il::Gc<__il::Il2CppString>;
            static fn get_Instance() -> __il::Gc<crate::Oculus::Platform::PlatformSettings>;
            static fn get_MobileAppID() -> __il::Gc<__il::Il2CppString>;
            static fn get_UseMobileAppIDInEditor() -> bool;
            static fn get_UseStandalonePlatform() -> bool;
            static fn set_AppID(value: __il::Gc<__il::Il2CppString>);
            static fn set_Instance(value: __il::Gc<crate::Oculus::Platform::PlatformSettings>);
            static fn set_MobileAppID(value: __il::Gc<__il::Il2CppString>);
            static fn set_UseMobileAppIDInEditor(value: bool);
            static fn set_UseStandalonePlatform(value: bool);
        }
    }
}
