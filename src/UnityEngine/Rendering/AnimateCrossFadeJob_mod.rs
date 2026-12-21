use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AnimateCrossFadeJob")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AnimateCrossFadeJob", feature = "UnityEngine+Rendering+AnimateCrossFadeJob")]
    struct AnimateCrossFadeJob {
        implements {
            crate::Unity::Jobs::IJobParallelFor,
        }
        fields {
            pub deltaTime: f32,
            pub crossFadeArray: crate::Unity::Collections::LowLevel::Unsafe::UnsafeList_1<u8>,
        }
        consts {
            k_BatchSize: i32 = 512i32;
            k_CrossfadeAnimationTimeS: f32 = 0.333f32;
            k_LODFadeOff: u8 = 255u8;
            k_MeshLODTransitionToLowerLODBit: u8 = 128u8;
        }
        methods {
            inst fn Execute(instanceIndex: i32);
        }
    }
}
