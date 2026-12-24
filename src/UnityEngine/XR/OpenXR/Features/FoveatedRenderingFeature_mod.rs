use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+Features+FoveatedRenderingFeature")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.Features", "FoveatedRenderingFeature", feature = "UnityEngine+XR+OpenXR+Features+FoveatedRenderingFeature")]
    class FoveatedRenderingFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, fields_at = 0x69, marker = UnityObject {
        fields {
            pub enableSubsampledLayout: bool,
        }
        consts {
            Library: &'static str = "UnityOpenXR";
            featureId: &'static str = "com.unity.openxr.feature.foveatedrendering";
        }
        methods {
            virtual(4) fn HookGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            static fn Internal_Unity_GetUseFoveatedRenderingLegacyMode() -> bool;
            static fn Internal_Unity_MetaSetSubsampledLayout(enableSubsampling: bool) -> crate::UnityEngine::XR::OpenXR::NativeTypes::XrResult;
            static fn Internal_Unity_SetUseFoveatedRenderingLegacyMode(value: bool);
            static fn Internal_Unity_intercept_xrGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            virtual(9) fn OnInstanceCreate(instance: u64) -> bool;
            static fn TrySetSubsampledLayoutEnabled(enableSubsampling: bool) -> bool;
            inst fn _ctor() = ".ctor";
            static fn get_isSubsampledLayoutEnabled() -> bool;
            static fn set_isSubsampledLayoutEnabled(value: bool);
        }
    }
}
