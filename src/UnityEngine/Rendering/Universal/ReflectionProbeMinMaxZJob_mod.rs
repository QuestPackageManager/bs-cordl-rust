use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+ReflectionProbeMinMaxZJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "ReflectionProbeMinMaxZJob", feature = "UnityEngine+Rendering+Universal+ReflectionProbeMinMaxZJob")]
    struct ReflectionProbeMinMaxZJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub worldToViews: crate::UnityEngine::Rendering::Universal::Fixed2_1<crate::Unity::Mathematics::float4x4>,
            pub reflectionProbes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleReflectionProbe>,
            pub reflectionProbeRotation: bool,
            pub minMaxZs: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
