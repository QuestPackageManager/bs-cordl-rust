use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+IRayTracingShader")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "IRayTracingShader", feature = "UnityEngine+Rendering+UnifiedRayTracing+IRayTracingShader")]
    interface IRayTracingShader, contract = IRayTracingShader_Methods {
        methods {
            virtual(9) fn Dispatch_GraphicsBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, argsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "Dispatch";
            virtual(8) fn Dispatch_u32_u32_u32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, width: u32, height: u32, depth: u32) = "Dispatch";
            virtual(13) fn GetThreadGroupSizes() -> crate::Unity::Mathematics::uint3;
            virtual(12) fn GetTraceScratchBufferRequiredSizeInBytes(width: u32, height: u32, depth: u32) -> u64;
            virtual(0) fn SetAccelerationStructure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, name: __il::Gc<__il::Il2CppString>, accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>);
            virtual(7) fn SetBufferParam_ComputeBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SetBufferParam";
            virtual(6) fn SetBufferParam_GraphicsBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "SetBufferParam";
            virtual(11) fn SetConstantBufferParam_ComputeBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>, offset: i32, _cordl_size: i32) = "SetConstantBufferParam";
            virtual(10) fn SetConstantBufferParam_GraphicsBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, offset: i32, _cordl_size: i32) = "SetConstantBufferParam";
            virtual(2) fn SetFloatParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: f32);
            virtual(1) fn SetIntParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: i32);
            virtual(4) fn SetMatrixParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: crate::UnityEngine::Matrix4x4);
            virtual(5) fn SetTextureParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, rt: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            virtual(3) fn SetVectorParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: crate::UnityEngine::Vector4);
        }
    }
}
