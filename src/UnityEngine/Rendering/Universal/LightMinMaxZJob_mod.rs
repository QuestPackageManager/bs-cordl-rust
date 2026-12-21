use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+LightMinMaxZJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "LightMinMaxZJob", feature = "UnityEngine+Rendering+Universal+LightMinMaxZJob")]
    struct LightMinMaxZJob {
        implements {
            crate::Unity::Jobs::IJobFor,
        }
        fields {
            pub worldToViews: crate::UnityEngine::Rendering::Universal::Fixed2_1<crate::Unity::Mathematics::float4x4>,
            pub lights: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::VisibleLight>,
            pub minMaxZs: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
        }
        methods {
            inst fn Execute(index: i32);
        }
    }
}
