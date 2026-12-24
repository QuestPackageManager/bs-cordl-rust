use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MetaXRSubsampledLayout")]
cordl_type! {
    #[il2cpp("Meta.XR", "MetaXRSubsampledLayout", feature = "Meta+XR+MetaXRSubsampledLayout")]
    class MetaXRSubsampledLayout: crate::UnityEngine::XR::OpenXR::Features::OpenXRFeature, marker = UnityObject {
        consts {
            extensionName: &'static str = "XR_META_vulkan_swapchain_create_info";
            featureId: &'static str = "com.meta.openxr.feature.subsampledLayout";
        }
        methods {
            static fn MetaSetSubsampledLayout(enabled: bool);
            ctor fn New();
            virtual(9) fn OnInstanceCreate(xrInstance: u64) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
