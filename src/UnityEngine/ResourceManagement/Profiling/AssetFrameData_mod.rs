use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ResourceManagement+Profiling+AssetFrameData")]
cordl_type! {
    #[il2cpp("UnityEngine.ResourceManagement.Profiling", "AssetFrameData", feature = "UnityEngine+ResourceManagement+Profiling+AssetFrameData")]
    struct AssetFrameData {
        fields {
            pub AssetCode: i32,
            pub BundleCode: i32,
            pub ReferenceCount: i32,
            pub PercentComplete: f32,
            pub Status: crate::UnityEngine::ResourceManagement::Profiling::ContentStatus,
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
        }
    }
}
