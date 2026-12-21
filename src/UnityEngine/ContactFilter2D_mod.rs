use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ContactFilter2D")]
cordl_type! {
    #[il2cpp("UnityEngine", "ContactFilter2D", feature = "UnityEngine+ContactFilter2D")]
    struct ContactFilter2D {
        fields {
            pub useTriggers: bool,
            pub useLayerMask: bool,
            pub useDepth: bool,
            pub useOutsideDepth: bool,
            pub useNormalAngle: bool,
            pub useOutsideNormalAngle: bool,
            pub layerMask: crate::UnityEngine::LayerMask,
            pub minDepth: f32,
            pub maxDepth: f32,
            pub minNormalAngle: f32,
            pub maxNormalAngle: f32,
        }
        methods {
            inst fn CheckConsistency();
            static fn CreateLegacyFilter(layerMask: i32, minDepth: f32, maxDepth: f32) -> crate::UnityEngine::ContactFilter2D;
            inst fn SetDepth(minDepth: f32, maxDepth: f32);
            inst fn SetLayerMask(layerMask: crate::UnityEngine::LayerMask);
        }
    }
}
