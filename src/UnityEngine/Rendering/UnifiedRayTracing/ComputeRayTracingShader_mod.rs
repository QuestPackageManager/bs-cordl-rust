use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingShader")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.UnifiedRayTracing", "ComputeRayTracingShader", feature = "UnityEngine+Rendering+UnifiedRayTracing+ComputeRayTracingShader")]
    class ComputeRayTracingShader: __il::Il2CppObject {
        implements {
            crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingShader,
        }
        fields {
            pub m_Shader: __il::Gc<crate::UnityEngine::ComputeShader>,
            pub m_KernelIndex: i32,
            pub m_ComputeIndirectDispatchDimsKernelIndex: i32,
            pub m_ThreadGroupSizes: crate::Unity::Mathematics::uint3,
            pub m_DispatchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>,
        }
        methods {
            inst fn DispatchIndirect(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, argsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn Dispatch_GraphicsBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, argsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "Dispatch";
            inst fn Dispatch_u32_u32_u32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, scratchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, width: u32, height: u32, depth: u32) = "Dispatch";
            inst fn GetThreadGroupSizes() -> crate::Unity::Mathematics::uint3;
            inst fn GetTraceScratchBufferRequiredSizeInBytes(width: u32, height: u32, depth: u32) -> u64;
            ctor fn New(shader: __il::Gc<crate::UnityEngine::ComputeShader>, dispatchFuncName: __il::Gc<__il::Il2CppString>, dispatchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn SetAccelerationStructure(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, name: __il::Gc<__il::Il2CppString>, accelStruct: __il::Gc<crate::UnityEngine::Rendering::UnifiedRayTracing::IRayTracingAccelStruct>);
            inst fn SetBufferParam_ComputeBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>) = "SetBufferParam";
            inst fn SetBufferParam_GraphicsBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = "SetBufferParam";
            inst fn SetConstantBufferParam_ComputeBuffer1(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::ComputeBuffer>, offset: i32, _cordl_size: i32) = "SetConstantBufferParam";
            inst fn SetConstantBufferParam_GraphicsBuffer0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, buffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>, offset: i32, _cordl_size: i32) = "SetConstantBufferParam";
            inst fn SetFloatParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: f32);
            inst fn SetIndirectDispatchDimensions(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, argsBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>);
            inst fn SetIntParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: i32);
            inst fn SetMatrixParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: crate::UnityEngine::Matrix4x4);
            inst fn SetTextureParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, rt: crate::UnityEngine::Rendering::RenderTargetIdentifier);
            inst fn SetVectorParam(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, nameID: i32, val: crate::UnityEngine::Vector4);
            inst fn _ctor(shader: __il::Gc<crate::UnityEngine::ComputeShader>, dispatchFuncName: __il::Gc<__il::Il2CppString>, dispatchBuffer: __il::Gc<crate::UnityEngine::GraphicsBuffer>) = ".ctor";
        }
    }
}
