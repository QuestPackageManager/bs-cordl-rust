use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+XR+OpenXR+OpenXRLoader")]
cordl_type! {
    #[il2cpp("UnityEngine.XR.OpenXR", "OpenXRLoader", feature = "UnityEngine+XR+OpenXR+OpenXRLoader")]
    class OpenXRLoader: crate::UnityEngine::XR::OpenXR::OpenXRLoaderBase, marker = UnityObject {
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
