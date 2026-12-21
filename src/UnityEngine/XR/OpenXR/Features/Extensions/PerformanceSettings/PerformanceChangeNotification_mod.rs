use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+PerformanceChangeNotification"
)]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features.Extensions.PerformanceSettings", "PerformanceChangeNotification", feature = "UnityEngine+XR+OpenXR+Features+Extensions+PerformanceSettings+PerformanceChangeNotification")]
    struct PerformanceChangeNotification {
        fields {
            pub domain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceDomain,
            pub subDomain: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceSubDomain,
            pub fromLevel: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceNotificationLevel,
            pub toLevel: crate::UnityEngine::XR::OpenXR::Features::Extensions::PerformanceSettings::PerformanceNotificationLevel,
        }
    }
}
