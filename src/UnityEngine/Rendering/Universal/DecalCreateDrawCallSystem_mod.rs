use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalCreateDrawCallSystem")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalCreateDrawCallSystem", feature = "UnityEngine+Rendering+Universal+DecalCreateDrawCallSystem")]
    class DecalCreateDrawCallSystem: __il::Il2CppObject {
        fields {
            pub m_EntityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>,
            pub m_Sampler: __il::Gc<crate::UnityEngine::Rendering::ProfilingSampler>,
            pub m_MaxDrawDistance: f32,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+Universal+DecalCreateDrawCallSystem+DrawCallJob")]
            pub DrawCallJob = crate::UnityEngine::Rendering::Universal::DecalCreateDrawCallSystem_DrawCallJob;
        }
        methods {
            inst fn Execute_0() = "Execute";
            inst fn Execute_DecalCachedChunk_DecalCulledChunk_DecalDrawCallChunk_i32_1(cachedChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCachedChunk>, culledChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalCulledChunk>, drawCallChunk: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalDrawCallChunk>, count: i32) = "Execute";
            ctor fn New(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>, maxDrawDistance: f32);
            inst fn _ctor(entityManager: __il::Gc<crate::UnityEngine::Rendering::Universal::DecalEntityManager>, maxDrawDistance: f32) = ".ctor";
            inst fn get_maxDrawDistance() -> f32;
            inst fn set_maxDrawDistance(value: f32);
        }
    }
}
#[cfg(
    feature = "cordl_class_UnityEngine+Rendering+Universal+DecalCreateDrawCallSystem+DrawCallJob"
)]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalCreateDrawCallSystem/DrawCallJob", feature = "UnityEngine+Rendering+Universal+DecalCreateDrawCallSystem+DrawCallJob")]
    struct DecalCreateDrawCallSystem_DrawCallJob {
        implements {
            crate::Unity::Jobs::IJob,
        }
        fields {
            pub decalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub normalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub sizeOffsets: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub drawDistances: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
            pub angleFades: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
            pub uvScaleBiases: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4>,
            pub layerMasks: crate::Unity::Collections::NativeArray_1<i32>,
            pub sceneLayerMasks: crate::Unity::Collections::NativeArray_1<u64>,
            pub fadeFactors: crate::Unity::Collections::NativeArray_1<f32>,
            pub boundingSpheres: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::BoundingSphere>,
            pub renderingLayerMasks: crate::Unity::Collections::NativeArray_1<u32>,
            pub cameraPosition: crate::UnityEngine::Vector3,
            pub sceneCullingMask: u64,
            pub cullingMask: i32,
            pub visibleDecalIndices: crate::Unity::Collections::NativeArray_1<i32>,
            pub visibleDecalCount: i32,
            pub maxDrawDistance: f32,
            pub decalToWorldsDraw: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub normalToDecalsDraw: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub renderingLayerMasksDraw: crate::Unity::Collections::NativeArray_1<f32>,
            pub subCalls: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::DecalSubDrawCall>,
            pub subCallCount: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            inst fn Execute();
        }
    }
}
