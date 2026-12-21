use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+GraphicsHelpers")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "GraphicsHelpers", feature = "UnityEngine+Rendering+UnifiedRayTracing+GraphicsHelpers")]
    class GraphicsHelpers: __il::Il2CppObject {
        methods {
            static fn CopyBuffer_CommandBuffer_GraphicsBuffer_i32_GraphicsBuffer_i32_0(copyShader: __il::Gc<crate::UnityEngine::ComputeShader>, cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, src: __il::Gc<crate::UnityEngine::GraphicsBuffer>, srcOffsetInDWords: i32, dst: __il::Gc<crate::UnityEngine::GraphicsBuffer>, dstOffsetInDwords: i32, sizeInDWords: i32) = "CopyBuffer";
            static fn CopyBuffer_GraphicsBuffer_i32_GraphicsBuffer_i32_1(copyShader: __il::Gc<crate::UnityEngine::ComputeShader>, src: __il::Gc<crate::UnityEngine::GraphicsBuffer>, srcOffsetInDWords: i32, dst: __il::Gc<crate::UnityEngine::GraphicsBuffer>, dstOffsetInDwords: i32, sizeInDwords: i32) = "CopyBuffer";
            static fn DivUp_i32_i32_0(x: i32, y: i32) -> i32 = "DivUp";
            static fn DivUp_i32_u32_1(x: i32, y: u32) -> i32 = "DivUp";
            static fn DivUp_u32_u32_2(x: u32, y: u32) -> u32 = "DivUp";
            static fn DivUp_uint3_uint3_3(x: crate::Unity::Mathematics::uint3, y: crate::Unity::Mathematics::uint3) -> crate::Unity::Mathematics::uint3 = "DivUp";
            static fn Flush(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            static fn ReallocateBuffer(copyShader: __il::Gc<crate::UnityEngine::ComputeShader>, oldCapacity: i32, newCapacity: i32, elementSizeInBytes: i32, buffer: __il::ByRefMut<__il::Gc<crate::UnityEngine::GraphicsBuffer>>) -> bool;
            static fn get_MaxGraphicsBufferSizeInBytes() -> i64;
            static fn get_MaxGraphicsBufferSizeInGigaBytes() -> f32;
        }
    }
}
