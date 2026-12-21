use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReceiverPlanes")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReceiverPlanes", feature = "UnityEngine+Rendering+ReceiverPlanes")]
    struct ReceiverPlanes {
        fields {
            pub planes: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Plane>,
            pub lightFacingPlaneCount: i32,
        }
        methods {
            static fn Create(cc: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::Rendering::ReceiverPlanes;
            static fn CreateEmptyForTesting(allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::Rendering::ReceiverPlanes;
            inst fn Dispose(job: crate::Unity::Jobs::JobHandle);
            static fn IsSignBitSet(x: f32) -> bool;
            inst fn LightFacingFrustumPlaneSubArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>;
            inst fn SilhouettePlaneSubArray() -> crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>;
        }
    }
}
