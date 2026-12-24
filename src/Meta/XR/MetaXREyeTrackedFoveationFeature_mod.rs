use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MetaXREyeTrackedFoveationFeature")]
cordl_type! {
    #[il2cpp("Meta.XR", "MetaXREyeTrackedFoveationFeature", feature = "Meta+XR+MetaXREyeTrackedFoveationFeature")]
    class MetaXREyeTrackedFoveationFeature: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            extensionName: &'static str = "XR_META_foveation_eye_tracked XR_FB_eye_tracking_social XR_META_vulkan_swapchain_create_info";
            featureId: &'static str = "com.meta.openxr.feature.eyetrackedfoveation";
        }
        methods {
            static fn MetaGetEyeTrackedFoveationSupported(supported: __il::ByRefMut<bool>);
            static fn MetaGetFoveationEyeTracked(isEyeTracked: __il::ByRefMut<bool>);
            static fn MetaSetFoveationEyeTracked(session: u64, isEyeTracked: bool);
            ctor fn New();
            virtual(11) fn OnSessionCreate(xrSession: u64);
            inst fn _ctor() = ".ctor";
            static fn get_eyeTrackedFoveatedRenderingEnabled() -> bool;
            static fn get_eyeTrackedFoveatedRenderingSupported() -> bool;
            static fn set_eyeTrackedFoveatedRenderingEnabled(value: bool);
        }
    }
}
