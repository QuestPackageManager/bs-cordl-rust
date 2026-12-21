use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+DecalDrawCallChunk")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "DecalDrawCallChunk", feature = "UnityEngine+Rendering+Universal+DecalDrawCallChunk")]
    class DecalDrawCallChunk: crate::UnityEngine::Rendering::Universal::DecalChunk {
        fields {
            pub decalToWorlds: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub normalToDecals: crate::Unity::Collections::NativeArray_1<crate::Unity::Mathematics::float4x4>,
            pub renderingLayerMasks: crate::Unity::Collections::NativeArray_1<f32>,
            pub subCalls: crate::Unity::Collections::NativeArray_1<crate::UnityEngine::Rendering::Universal::DecalSubDrawCall>,
            pub subCallCounts: crate::Unity::Collections::NativeArray_1<i32>,
        }
        methods {
            virtual(8) fn Dispose();
            ctor fn New();
            virtual(6) fn RemoveAtSwapBack(entityIndex: i32);
            virtual(7) fn SetCapacity(newCapacity: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_subCallCount() -> i32;
            inst fn set_subCallCount(value: i32);
        }
    }
}
