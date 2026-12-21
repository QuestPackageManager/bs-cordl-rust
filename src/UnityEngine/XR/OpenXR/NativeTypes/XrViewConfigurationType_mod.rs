use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+NativeTypes+XrViewConfigurationType")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR.NativeTypes", "XrViewConfigurationType")]
    enum XrViewConfigurationType: i32 {
        PrimaryMono = 1i32,
        PrimaryQuadVarjo = 1000037000i32,
        PrimaryStereo = 2i32,
        SecondaryMonoFirstPersonObserver = 1000054000i32,
        SecondaryMonoThirdPersonObserver = 1000145000i32,
    }
}
