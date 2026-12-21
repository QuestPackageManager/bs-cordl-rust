use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ParallelBitArray")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ParallelBitArray", feature = "UnityEngine+Rendering+ParallelBitArray")]
    struct ParallelBitArray {
        fields {
            pub m_Allocator: crate::Unity::Collections::Allocator,
            pub m_Bits: crate::Unity::Collections::NativeArray_1<i64>,
            pub m_Length: i32,
        }
        methods {
            inst fn ChunkCount() -> i32;
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose_JobHandle1(inputDeps: crate::Unity::Jobs::JobHandle) = "Dispose";
            inst fn FillZeroes(length: i32);
            inst fn Get(index: i32) -> bool;
            inst fn GetBitsArray() -> crate::Unity::Collections::NativeArray_1<i64>;
            inst fn GetChunk(chunk_index: i32) -> u64;
            inst fn GetSubArray(length: i32) -> crate::UnityEngine::Rendering::ParallelBitArray;
            inst fn InterlockedOrChunk(chunk_index: i32, chunk_bits: u64);
            inst fn InterlockedReadChunk(chunk_index: i32) -> u64;
            inst fn Resize(newLength: i32);
            inst fn Set(index: i32, value: bool);
            inst fn SetChunk(chunk_index: i32, chunk_bits: u64);
            inst fn _ctor(length: i32, allocator: crate::Unity::Collections::Allocator, options: crate::Unity::Collections::NativeArrayOptions) = ".ctor";
            inst fn get_IsCreated() -> bool;
            inst fn get_Length() -> i32;
        }
    }
}
