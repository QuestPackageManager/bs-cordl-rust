use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
cordl_type! {
    #[il2cpp("UnityEditor.XR.OpenXR.Analytics", "AdditiveActionsAnalytics", feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics")]
    class AdditiveActionsAnalytics: __il::Il2CppObject {
        consts {
            kEventName: &'static str = "xr_additive_playmode_usage";
            kMaxItems: i32 = 1000i32;
            kMaxPerHour: i32 = 1000i32;
            kVendorKey: &'static str = "unity.xr.openxr";
            kVersion: i32 = 1i32;
        }
        types {
            #[cfg(feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
            pub Payload = crate::UnityEditor::XR::OpenXR::Analytics::AdditiveActionsAnalytics_Payload;
        }
        methods {
            static fn Send(additiveProfileName: __il::Gc<__il::Il2CppString>, augmentedProfiles: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, additiveActionNames: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
cordl_type! {
    #[il2cpp("UnityEditor.XR.OpenXR.Analytics", "AdditiveActionsAnalytics/Payload", feature = "UnityEditor+XR+OpenXR+Analytics+AdditiveActionsAnalytics+Payload")]
    struct AdditiveActionsAnalytics_Payload {
        fields {
            pub additive_profile_name: __il::Gc<__il::Il2CppString>,
            pub augmented_profiles: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub additive_action_names: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
    }
}
