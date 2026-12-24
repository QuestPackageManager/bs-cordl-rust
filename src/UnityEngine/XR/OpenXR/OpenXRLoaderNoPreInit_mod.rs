use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRLoaderNoPreInit")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRLoaderNoPreInit", feature = "UnityEngine+XR+OpenXR+OpenXRLoaderNoPreInit")]
    class OpenXRLoaderNoPreInit: crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
