use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+InstanceOcclusionTestSubviewSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "InstanceOcclusionTestSubviewSettings", feature = "UnityEngine+Rendering+InstanceOcclusionTestSubviewSettings")]
    struct InstanceOcclusionTestSubviewSettings {
        fields {
            pub testCount: i32,
            pub occluderSubviewIndices: i32,
            pub occluderSubviewMask: i32,
            pub cullingSplitIndices: i32,
            pub cullingSplitMask: i32,
        }
        methods {
            static fn FromSpan(subviewOcclusionTests: crate::System::ReadOnlySpan_1<crate::UnityEngine::Rendering::SubviewOcclusionTest>) -> crate::UnityEngine::Rendering::InstanceOcclusionTestSubviewSettings;
        }
    }
}
