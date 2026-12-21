use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+RadeonRays+RadeonRaysShaders")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.RadeonRays", "RadeonRaysShaders", feature = "UnityEngine+Rendering+RadeonRays+RadeonRaysShaders")]
    class RadeonRaysShaders: __il::Il2CppObject {
        fields {
            pub bitHistogram: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub blockReducePart: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub blockScan: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub buildHlbvh: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub restructureBvh: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub scatter: __il::Gc<crate::UnityEngine::ComputeShader>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
