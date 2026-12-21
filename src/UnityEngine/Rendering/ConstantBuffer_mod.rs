use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ConstantBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ConstantBuffer", feature = "UnityEngine+Rendering+ConstantBuffer")]
    class ConstantBuffer: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn PushGlobal_BaseCommandBuffer_ByRef_i32_1<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, data: __il::ByRef<CBType>, shaderId: i32) = "PushGlobal";
            static fn PushGlobal_ByRef_i32_2<CBType>(data: __il::ByRef<CBType>, shaderId: i32) = "PushGlobal";
            static fn PushGlobal_CommandBuffer_ByRef_i32_0<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRef<CBType>, shaderId: i32) = "PushGlobal";
            static fn Push_BaseCommandBuffer_ByRef_Material_i32_4<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, data: __il::ByRef<CBType>, mat: __il::Gc<crate::UnityEngine::Material>, shaderId: i32) = "Push";
            static fn Push_ByRef_ComputeShader_i32_2<CBType>(data: __il::ByRef<CBType>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Push";
            static fn Push_ByRef_Material_i32_5<CBType>(data: __il::ByRef<CBType>, mat: __il::Gc<crate::UnityEngine::Material>, shaderId: i32) = "Push";
            static fn Push_CommandBuffer_ByRef_ComputeShader_i32_0<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRef<CBType>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Push";
            static fn Push_CommandBuffer_ByRef_Material_i32_3<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRef<CBType>, mat: __il::Gc<crate::UnityEngine::Material>, shaderId: i32) = "Push";
            static fn Push_IComputeCommandBuffer_ByRef_ComputeShader_i32_1<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, data: __il::ByRef<CBType>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Push";
            static fn Register(cb: __il::Gc<crate::UnityEngine::Rendering::ConstantBufferBase>);
            static fn ReleaseAll();
            static fn SetGlobal_BaseCommandBuffer_i32_1<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, shaderId: i32) = "SetGlobal";
            static fn SetGlobal_CommandBuffer_i32_0<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, shaderId: i32) = "SetGlobal";
            static fn SetGlobal_i32_2<CBType>(shaderId: i32) = "SetGlobal";
            static fn Set_CommandBuffer_ComputeShader_i32_0<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Set";
            static fn Set_ComputeShader_i32_2<CBType>(cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Set";
            static fn Set_IComputeCommandBuffer_ComputeShader_i32_1<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::IComputeCommandBuffer>, cs: __il::Gc<crate::UnityEngine::ComputeShader>, shaderId: i32) = "Set";
            static fn Set_Material_i32_3<CBType>(mat: __il::Gc<crate::UnityEngine::Material>, shaderId: i32) = "Set";
            static fn UpdateData_BaseCommandBuffer_ByRef1<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::BaseCommandBuffer>, data: __il::ByRef<CBType>) = "UpdateData";
            static fn UpdateData_ByRef2<CBType>(data: __il::ByRef<CBType>) = "UpdateData";
            static fn UpdateData_CommandBuffer_ByRef0<CBType>(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, data: __il::ByRef<CBType>) = "UpdateData";
            inst fn _ctor() = ".ctor";
        }
    }
}
