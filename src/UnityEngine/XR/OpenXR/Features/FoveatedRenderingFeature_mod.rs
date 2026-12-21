use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+FoveatedRenderingFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "FoveatedRenderingFeature", feature = "UnityEngine+XR+OpenXR+Features+FoveatedRenderingFeature")]
    class FoveatedRenderingFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature {
        consts {
            Library: &'static str = "UnityOpenXR";
            featureId: &'static str = "com.unity.openxr.feature.foveatedrendering";
        }
        methods {
            virtual(4) fn HookGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Internal_Unity_GetUseFoveatedRenderingLegacyMode() -> bool;
            static fn Internal_Unity_SetUseFoveatedRenderingLegacyMode(value: bool);
            static fn Internal_Unity_intercept_xrGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(instance: u64) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
