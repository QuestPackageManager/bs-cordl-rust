use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+BundleFrameData")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "BundleFrameData", feature = "UnityEngine+ResourceManagement+Profiling+BundleFrameData")]
    struct BundleFrameData {
        fields {
            pub BundleCode: i32,
            pub ReferenceCount: i32,
            pub PercentComplete: f32,
            pub Status: crate::UnityEngine::ResourceManagement::Profiling::ContentStatus,
            pub Source: crate::UnityEngine::ResourceManagement::Util::BundleSource,
            pub LoadingOptions: crate::UnityEngine::ResourceManagement::Profiling::BundleOptions,
        }
    }
}
