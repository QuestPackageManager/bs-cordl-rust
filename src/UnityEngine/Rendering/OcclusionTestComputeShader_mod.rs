use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+OcclusionTestComputeShader")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "OcclusionTestComputeShader", feature = "UnityEngine+Rendering+OcclusionTestComputeShader")]
    struct OcclusionTestComputeShader {
        fields {
            pub cs: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub occlusionDebugKeyword: crate::UnityEngine::Rendering::LocalKeyword,
        }
        methods {
            inst fn Init(cs: __il::Gc<crate::UnityEngine::ComputeShader>);
        }
    }
}
