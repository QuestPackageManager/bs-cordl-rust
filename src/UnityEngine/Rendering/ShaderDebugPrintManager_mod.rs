use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderDebugPrintManager")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderDebugPrintManager", feature = "UnityEngine+Rendering+ShaderDebugPrintManager")]
    class ShaderDebugPrintManager: __il::Il2CppObject {
        fields {
            pub m_OutputBuffers: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::GraphicsBuffer>>>,
            pub m_ReadbackRequests: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>>,
            pub m_BufferReadCompleteAction: __il::Gc<crate::System::Action_1<crate::UnityEngine::Rendering::AsyncGPUReadbackRequest>>,
            pub m_FrameCounter: i32,
            pub m_FrameCleared: bool,
            pub m_OutputLine: __il::Gc<__il::Il2CppString>,
            pub m_OutputAction: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
        }
        consts {
            k_FramesInFlight: i32 = 4i32;
            k_MaxBufferElements: i32 = 16384i32;
            k_TypeHasTag: u32 = 128u32;
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+ShaderDebugPrintManager+DebugValueType")]
            pub DebugValueType = crate::UnityEngine::Rendering::ShaderDebugPrintManager_DebugValueType;
            #[cfg(feature = "UnityEngine+Rendering+ShaderDebugPrintManager+Profiling")]
            pub Profiling = crate::UnityEngine::Rendering::ShaderDebugPrintManager_Profiling;
        }
        methods {
            inst fn BufferReadComplete(request: crate::UnityEngine::Rendering::AsyncGPUReadbackRequest);
            inst fn ClearShaderDebugPrintBuffer();
            inst fn DebugValueTypeToElemSize(_cordl_type: crate::UnityEngine::Rendering::ShaderDebugPrintManager_DebugValueType) -> i32;
            inst fn DefaultOutput(line: __il::Gc<__il::Il2CppString>);
            inst fn EndFrame();
            ctor fn New();
            inst fn PrintImmediate();
            inst fn SetShaderDebugPrintBindings(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>);
            inst fn SetShaderDebugPrintInputConstants(cmd: __il::Gc<crate::UnityEngine::Rendering::CommandBuffer>, input: crate::UnityEngine::Rendering::ShaderDebugPrintInput);
            inst fn _ctor() = ".ctor";
            static fn get_instance() -> __il::Gc<crate::UnityEngine::Rendering::ShaderDebugPrintManager>;
            inst fn get_outputLine() -> __il::Gc<__il::Il2CppString>;
            inst fn set_outputAction(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderDebugPrintManager+DebugValueType")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderDebugPrintManager/DebugValueType")]
    enum ShaderDebugPrintManager_DebugValueType: i32 {
        TypeBool = 13i32,
        TypeFloat = 3i32,
        TypeFloat2 = 6i32,
        TypeFloat3 = 9i32,
        TypeFloat4 = 12i32,
        TypeInt = 2i32,
        TypeInt2 = 5i32,
        TypeInt3 = 8i32,
        TypeInt4 = 11i32,
        TypeUint = 1i32,
        TypeUint2 = 4i32,
        TypeUint3 = 7i32,
        TypeUint4 = 10i32,
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+ShaderDebugPrintManager+Profiling")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "ShaderDebugPrintManager/Profiling", feature = "UnityEngine+Rendering+ShaderDebugPrintManager+Profiling")]
    class ShaderDebugPrintManager_Profiling: __il::Il2CppObject {}
}
