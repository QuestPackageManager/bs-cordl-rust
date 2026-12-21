use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandList")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandList", feature = "UnityEngine+UIElements+UIR+CommandList")]
    class CommandList: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_Owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_VertexDecl: crate::System::IntPtr,
            pub m_StencilState: crate::System::IntPtr,
            pub constantProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub batchProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub handle: crate::System::Runtime::InteropServices::GCHandle,
            pub m_Commands: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::SerializedCommand>>,
            pub m_GpuTextureData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_DrawRanges: __il::Gc<crate::UnityEngine::UIElements::UIR::NativeList_1<crate::UnityEngine::UIElements::UIR::DrawBufferRange>>,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn ApplyBatchProps();
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawRanges(ib: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<u16>>, vb: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<crate::UnityEngine::UIElements::Vertex>>, ranges: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::UIR::DrawBufferRange>);
            inst fn Execute();
            ctor fn New(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, vertexDecl: crate::System::IntPtr, stencilState: crate::System::IntPtr);
            inst fn Reset(newOwner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            inst fn SetTexture(name: i32, texture: __il::Gc<crate::UnityEngine::Texture>, gpuDataOffset: i32, gpuData0: crate::UnityEngine::Vector4, gpuData1: crate::UnityEngine::Vector4);
            inst fn _ctor(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, vertexDecl: crate::System::IntPtr, stencilState: crate::System::IntPtr) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
