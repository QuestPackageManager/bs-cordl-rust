use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRManagementAnalytics")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRManagementAnalytics", feature = "UnityEngine+XR+Management+XRManagementAnalytics")]
    class XRManagementAnalytics: __il::Il2CppObject {
        consts {
            kEventBuild: &'static str = "xrmanagment_build";
            kMaxEventsPerHour: i32 = 1000i32;
            kMaxNumberOfElements: i32 = 1000i32;
            kVendorKey: &'static str = "unity.xrmanagement";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+Management+XRManagementAnalytics+BuildEvent")]
            pub BuildEvent = crate::UnityEngine::XR::Management::XRManagementAnalytics_BuildEvent;
        }
        methods {
            static fn Initialize() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+XR+Management+XRManagementAnalytics+BuildEvent")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.Management", "XRManagementAnalytics/BuildEvent", feature = "UnityEngine+XR+Management+XRManagementAnalytics+BuildEvent")]
    struct XRManagementAnalytics_BuildEvent {
        fields {
            pub buildGuid: __il::Gc<__il::Il2CppString>,
            pub buildTarget: __il::Gc<__il::Il2CppString>,
            pub buildTargetGroup: __il::Gc<__il::Il2CppString>,
            pub assigned_loaders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
    }
}
