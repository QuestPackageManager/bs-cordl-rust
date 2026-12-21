use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReceiverSphereCuller")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReceiverSphereCuller", feature = "UnityEngine+Rendering+ReceiverSphereCuller")]
    struct ReceiverSphereCuller {
        fields {
            pub splitInfos: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::ReceiverSphereCuller_SplitInfo>,
            pub worldToLightSpaceRotation: crate::Unity::Mathematics::float3x3,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ReceiverSphereCuller+SplitInfo")]
            pub SplitInfo = crate::UnityEngine::Rendering::ReceiverSphereCuller_SplitInfo;
        }
        methods {
            static fn ComputeSplitVisibilityMask(lightFacingFrustumPlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>, splitInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::ReceiverSphereCuller_SplitInfo>, worldToLightSpaceRotation: crate::Unity::Mathematics::float3x3, bounds: __il::ByRef<crate::UnityEngine::Rendering::AABB>) -> u32;
            static fn Create(cc: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::Rendering::ReceiverSphereCuller;
            static fn CreateEmptyForTesting(allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::Rendering::ReceiverSphereCuller;
            inst fn Dispose(job: crate::Unity::Jobs::JobHandle);
            static fn DistanceUntilCylinderFullyCrossesPlane(cylinderCenter: crate::Unity::Mathematics::float3, cylinderDirection: crate::Unity::Mathematics::float3, cylinderRadius: f32, plane: crate::UnityEngine::Plane) -> f32;
            inst fn UseReceiverPlanes() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ReceiverSphereCuller+SplitInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ReceiverSphereCuller/SplitInfo", feature = "UnityEngine+Rendering+ReceiverSphereCuller+SplitInfo")]
    struct ReceiverSphereCuller_SplitInfo {
        fields {
            pub receiverSphereLightSpace: crate::Unity::Mathematics::float4,
            pub cascadeBlendCullingFactor: f32,
        }
    }
}
