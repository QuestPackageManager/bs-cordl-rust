use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRAnalytics")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRAnalytics", feature = "UnityEngine+XR+OpenXR+OpenXRAnalytics")]
    class OpenXRAnalytics: __il::Il2CppObject {
        consts {
            kEventInitialize: &'static str = "openxr_initialize";
            kMaxEventsPerHour: i32 = 1000i32;
            kMaxNumberOfElements: i32 = 1000i32;
            kVendorKey: &'static str = "unity.openxr";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+OpenXRAnalytics+InitializeEvent")]
            pub InitializeEvent = crate::UnityEngine::XR::OpenXR::OpenXRAnalytics_InitializeEvent;
        }
        methods {
            static fn CreateInitializeEvent(success: bool) -> crate::UnityEngine::XR::OpenXR::OpenXRAnalytics_InitializeEvent;
            static fn Initialize() -> bool;
            static fn SendInitializeEvent(success: bool);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRAnalytics+InitializeEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRAnalytics/InitializeEvent", feature = "UnityEngine+XR+OpenXR+OpenXRAnalytics+InitializeEvent")]
    struct OpenXRAnalytics_InitializeEvent {
        fields {
            pub success: bool,
            pub runtime: __il::Gc<__il::Il2CppString>,
            pub runtime_version: __il::Gc<__il::Il2CppString>,
            pub plugin_version: __il::Gc<__il::Il2CppString>,
            pub api_version: __il::Gc<__il::Il2CppString>,
            pub available_extensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub enabled_extensions: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub enabled_features: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub failed_features: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
    }
}
