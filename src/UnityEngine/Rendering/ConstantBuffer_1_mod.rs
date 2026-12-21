use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ConstantBuffer_1")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ConstantBuffer`1", feature = "UnityEngine+Rendering+ConstantBuffer_1")]
    class ConstantBuffer_1<CBType>: crate::UnityEngine::Rendering::ConstantBufferBase {
        fields {
            pub m_GlobalBindings: __il::Gc<crate::System::Collections::Generic::HashSet_1<i32>>,
            pub m_Data: __il::Gc<__il::Il2CppArray<CBType>>,
            pub m_GPUConstantBuffer: __il::Gc<crate::UnityEngine::ComputeBuffer>,
        }
        methods {
            ctor fn New();
            inst fn PushGlobal_BaseCommandBuffer_ByRef_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, data: __il::ByRef<CBType>, shaderId: i32) = "PushGlobal";
            inst fn PushGlobal_ByRef_i32_2(data: __il::ByRef<CBType>, shaderId: i32) = "PushGlobal";
            inst fn PushGlobal_CommandBuffer_ByRef_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRef<CBType>, shaderId: i32) = "PushGlobal";
            virtual(4) fn Release();
            inst fn SetGlobal_BaseCommandBuffer_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, shaderId: i32) = "SetGlobal";
            inst fn SetGlobal_CommandBuffer_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, shaderId: i32) = "SetGlobal";
            inst fn SetGlobal_i32_2(shaderId: i32) = "SetGlobal";
            inst fn Set_CommandBuffer_ComputeShader_i32_0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Set";
            inst fn Set_ComputeShader_i32_2(cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Set";
            inst fn Set_IComputeCommandBuffer_ComputeShader_i32_1(cmd: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Set";
            inst fn Set_MaterialPropertyBlock_i32_4(mpb: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>, shaderId: i32) = "Set";
            inst fn Set_Material_i32_3(mat: __il::Gc<crate::UnityEngine::Material>, shaderId: i32) = "Set";
            inst fn UpdateData_BaseCommandBuffer_ByRef1(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, data: __il::ByRef<CBType>) = "UpdateData";
            inst fn UpdateData_ByRef2(data: __il::ByRef<CBType>) = "UpdateData";
            inst fn UpdateData_CommandBuffer_ByRef0(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRef<CBType>) = "UpdateData";
            inst fn _ctor() = ".ctor";
        }
    }
}
