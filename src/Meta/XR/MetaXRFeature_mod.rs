use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MetaXRFeature")]
cordl_type! {
    #[il2cpp("Meta.XR", "MetaXRFeature", feature = "Meta+XR+MetaXRFeature")]
    class MetaXRFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            featureId: &'static str = "com.meta.openxr.feature.metaxr";
        }
        methods {
            virtual(4) fn HookGetInstanceProcAddr(func: crate::System::IntPtr) -> crate::System::IntPtr;
            ctor fn New();
            virtual(12) fn OnAppSpaceChange(xrSpace: u64);
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            virtual(18) fn OnInstanceDestroy(xrInstance: u64);
            virtual(14) fn OnSessionBegin(xrSession: u64);
            virtual(11) fn OnSessionCreate(xrSession: u64);
            virtual(17) fn OnSessionDestroy(xrSession: u64);
            virtual(15) fn OnSessionEnd(xrSession: u64);
            virtual(16) fn OnSessionExiting(xrSession: u64);
            virtual(13) fn OnSessionStateChange(oldState: i32, newState: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_userPresent() -> bool;
        }
    }
}
