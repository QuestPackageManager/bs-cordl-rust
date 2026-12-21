use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FrustumPlaneCuller")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FrustumPlaneCuller", feature = "UnityEngine+Rendering+FrustumPlaneCuller")]
    struct FrustumPlaneCuller {
        fields {
            pub planePackets: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_PlanePacket4>,
            pub splitInfos: crate::Unity::Collections::NativeList_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_SplitInfo>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+FrustumPlaneCuller+PlanePacket4")]
            pub PlanePacket4 = crate::UnityEngine::Rendering::FrustumPlaneCuller_PlanePacket4;
            #[cfg(feature = "UnityEngine+Rendering+FrustumPlaneCuller+SplitInfo")]
            pub SplitInfo = crate::UnityEngine::Rendering::FrustumPlaneCuller_SplitInfo;
        }
        methods {
            static fn ComputeSplitVisibilityMask(planePackets: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_PlanePacket4>, splitInfos: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::FrustumPlaneCuller_SplitInfo>, bounds: __il::ByRef<crate::UnityEngine::Rendering::AABB>) -> u32;
            static fn Create(cc: __il::ByRef<crate::UnityEngine::Rendering::BatchCullingContext>, receiverPlanes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>, receiverSphereCuller: __il::ByRef<crate::UnityEngine::Rendering::ReceiverSphereCuller>, allocator: crate::Unity::Collections::Allocator) -> crate::UnityEngine::Rendering::FrustumPlaneCuller;
            inst fn Dispose(job: crate::Unity::Jobs::JobHandle);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FrustumPlaneCuller+PlanePacket4")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FrustumPlaneCuller/PlanePacket4", feature = "UnityEngine+Rendering+FrustumPlaneCuller+PlanePacket4")]
    struct FrustumPlaneCuller_PlanePacket4 {
        fields {
            pub nx: crate::Unity::Mathematics::float4,
            pub ny: crate::Unity::Mathematics::float4,
            pub nz: crate::Unity::Mathematics::float4,
            pub d: crate::Unity::Mathematics::float4,
            pub nxAbs: crate::Unity::Mathematics::float4,
            pub nyAbs: crate::Unity::Mathematics::float4,
            pub nzAbs: crate::Unity::Mathematics::float4,
        }
        methods {
            inst fn _ctor(planes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Plane>, offset: i32, limit: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+FrustumPlaneCuller+SplitInfo")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "FrustumPlaneCuller/SplitInfo", feature = "UnityEngine+Rendering+FrustumPlaneCuller+SplitInfo")]
    struct FrustumPlaneCuller_SplitInfo {
        fields {
            pub packetCount: i32,
        }
    }
}
