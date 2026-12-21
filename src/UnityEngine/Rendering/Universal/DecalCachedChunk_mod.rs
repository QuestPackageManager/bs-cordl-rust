use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalCachedChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalCachedChunk", feature = "UnityEngine+Rendering+Universal+DecalCachedChunk")]
    class DecalCachedChunk: crate::UnityEngine::Rendering::Universal::DecalChunk {
        fields {
            pub propertyBlock: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub passIndexDBuffer: i32,
            pub passIndexEmissive: i32,
            pub passIndexScreenSpace: i32,
            pub passIndexGBuffer: i32,
            pub drawOrder: i32,
            pub isCreated: bool,
            pub decalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub normalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub sizeOffsets: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub drawDistances: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
            pub angleFades: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float2>,
            pub uvScaleBias: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4>,
            pub layerMasks: crate::Unity::Collections::NativeArray_1<i32>,
            pub sceneLayerMasks: crate::Unity::Collections::NativeArray_1<u64>,
            pub fadeFactors: crate::Unity::Collections::NativeArray_1<f32>,
            pub boundingSpheres: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::BoundingSphere>,
            pub scaleModes: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::DecalScaleMode>,
            pub renderingLayerMasks: crate::Unity::Collections::NativeArray_1<u32>,
            pub positions: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float3>,
            pub rotation: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::quaternion>,
            pub scales: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float3>,
            pub dirty: crate::Unity::Collections::NativeArray_1<bool>,
            pub boundingSphereArray: __il::Gc<__il::Il2CppArray<crate::UnityEngine::BoundingSphere>>,
        }
        methods {
            virtual(8) fn Dispose();
            ctor fn New();
            virtual(6) fn RemoveAtSwapBack(entityIndex: i32);
            virtual(7) fn SetCapacity(newCapacity: i32);
            inst fn _ctor() = ".ctor";
        }
    }
}
