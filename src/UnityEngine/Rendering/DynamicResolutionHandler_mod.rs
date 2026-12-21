use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicResolutionHandler+ScalerContainer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicResolutionHandler/ScalerContainer", feature = "UnityEngine+Rendering+DynamicResolutionHandler+ScalerContainer")]
    struct DynamicResolutionHandler_ScalerContainer {
        fields {
            pub _cordl_type: crate::UnityEngine::Rendering::DynamicResScalePolicyType,
            pub method: __il::Gc<crate::UnityEngine::Rendering::PerformDynamicRes>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+DynamicResolutionHandler+UpsamplerScheduleType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "DynamicResolutionHandler/UpsamplerScheduleType")]
    enum DynamicResolutionHandler_UpsamplerScheduleType: i32 {
        AfterDepthOfField = 1i32,
        AfterPost = 2i32,
        BeforePost = 0i32,
    }
}
