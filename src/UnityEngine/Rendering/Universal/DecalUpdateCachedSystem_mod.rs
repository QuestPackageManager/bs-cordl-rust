use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalUpdateCachedSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalUpdateCachedSystem", feature = "UnityEngine+Rendering+Universal+DecalUpdateCachedSystem")]
    class DecalUpdateCachedSystem: __il::Il2CppObject {
        fields {
            pub m_EntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_SamplerJob: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalUpdateCachedSystem+UpdateTransformsJob")]
            pub UpdateTransformsJob = crate::UnityEngine::Rendering::Universal::DecalUpdateCachedSystem_UpdateTransformsJob;
        }
        methods {
            inst fn Execute_0() = "Execute";
            inst fn Execute_DecalEntityChunk_DecalCachedChunk_i32_1(entityChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityChunk>, cachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, count: i32) = "Execute";
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DecalUpdateCachedSystem+UpdateTransformsJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalUpdateCachedSystem/UpdateTransformsJob", feature = "UnityEngine+Rendering+Universal+DecalUpdateCachedSystem+UpdateTransformsJob")]
    struct DecalUpdateCachedSystem_UpdateTransformsJob {
        implements {
            crate::UnityEngine::Jobs::IJobParallelForTransform,
        }
        fields {
            pub positions: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float3>,
            pub rotations: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::quaternion>,
            pub scales: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float3>,
            pub dirty: crate::Unity::Collections::NativeArray_1<bool>,
            pub scaleModes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::DecalScaleMode>,
            pub sizeOffsets: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub decalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub normalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub boundingSpheres: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::BoundingSphere>,
            pub minDistance: f32,
        }
        methods {
            inst fn DistanceBetweenQuaternions(a: crate::Unity::Mathematics::quaternion, b: crate::Unity::Mathematics::quaternion) -> f32;
            inst fn Execute(index: i32, transform: crate::UnityEngine::Jobs::TransformAccess);
            inst fn GetDecalProjectBoundingSphere(decalToWorld: crate::UnityEngine::Matrix4x4) -> crate::UnityEngine::BoundingSphere;
        }
    }
}
