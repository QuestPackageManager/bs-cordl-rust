use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Extensions.PerformanceSettings", "XrPerformanceSettingsFeature", feature = "UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature")]
    class XrPerformanceSettingsFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            extensionString: &'static str = "XR_EXT_performance_settings";
            featureId: &'static str = "com.unity.openxr.feature.extension.performance_settings";
        }
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature+NativeApi")]
            pub NativeApi = crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::XrPerformanceSettingsFeature_NativeApi;
        }
        methods {
            ctor fn New();
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            static fn OnXrPerformanceNotificationCallback(notification: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceChangeNotification);
            static fn SetPerformanceLevelHint(domain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceDomain, level: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceLevelHint) -> bool;
            inst fn _ctor() = ".ctor";
            static fn add_OnXrPerformanceChangeNotification(value: __il::Gc<crate::UnityEngine::Events::UnityAction_1<crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceChangeNotification>>);
            static fn remove_OnXrPerformanceChangeNotification(value: __il::Gc<crate::UnityEngine::Events::UnityAction_1<crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceChangeNotification>>);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature+NativeApi"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Extensions.PerformanceSettings", "XrPerformanceSettingsFeature/NativeApi", feature = "UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature+NativeApi")]
    class XrPerformanceSettingsFeature_NativeApi: __il::Il2CppObject {
        types {
            #[cfg(feature = "UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature+NativeApi+XrPerformanceNotificationDelegate")]
            pub XrPerformanceNotificationDelegate = crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::XrPerformanceSettingsFeature_NativeApi_XrPerformanceNotificationDelegate;
        }
        methods {
            static fn xr_performance_settings_setEventCallback(callback: __il::Gc<crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::XrPerformanceSettingsFeature_NativeApi_XrPerformanceNotificationDelegate>) -> bool;
            static fn xr_performance_settings_setPerformanceLevel(domain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceDomain, level: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceLevelHint) -> bool;
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature+NativeApi+XrPerformanceNotificationDelegate"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Extensions.PerformanceSettings", "XrPerformanceSettingsFeature/NativeApi/XrPerformanceNotificationDelegate", feature = "UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+XrPerformanceSettingsFeature+NativeApi+XrPerformanceNotificationDelegate")]
    class XrPerformanceSettingsFeature_NativeApi_XrPerformanceNotificationDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(notification: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceChangeNotification, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(notification: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceChangeNotification);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
