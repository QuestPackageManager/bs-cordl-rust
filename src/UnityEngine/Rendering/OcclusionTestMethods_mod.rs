use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionTestMethods")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionTestMethods", feature = "UnityEngine+Rendering+OcclusionTestMethods")]
    class OcclusionTestMethods: __il::Il2CppObject {
        methods {
            static fn GetBatchLayerMask(occlusionTest: crate::UnityEngine::Rendering::OcclusionTest) -> u32;
        }
    }
}
