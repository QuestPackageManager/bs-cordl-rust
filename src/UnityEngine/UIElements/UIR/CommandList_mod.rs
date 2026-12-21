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
            pub m_Renderer: __il::Gc<crate::UnityEngine::UIElements::UIRenderer>,
            pub m_VertexDecl: crate::System::IntPtr,
            pub m_StencilState: crate::System::IntPtr,
            pub constantProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>,
            pub handle: crate::System::Runtime::InteropServices::GCHandle,
            pub m_Material: __il::Gc<crate::UnityEngine::Material>,
            pub flags: crate::UnityEngine::UIElements::UIR::CommandFlags,
            pub m_Commands: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::SerializedCommand>>,
            pub m_GpuTextureData: __il::Gc<__il::Il2CppArray<crate::UnityEngine::Vector4>>,
            pub m_DrawRanges: __il::Gc<crate::UnityEngine::UIElements::UIR::NativeList_1<crate::UnityEngine::UIElements::UIR::DrawBufferRange>>,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn ApplyBatchProps();
            inst fn ApplyUserProps(userProps: __il::Gc<crate::UnityEngine::MaterialPropertyBlock>);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawRanges(ib: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<u16>>, vb: __il::Gc<crate::UnityEngine::UIElements::UIR::Utility_GPUBuffer_1<crate::UnityEngine::UIElements::Vertex>>, ranges: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::UIR::DrawBufferRange>);
            inst fn Execute();
            inst fn Init(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, material: __il::Gc<crate::UnityEngine::Material>, commandFlags: crate::UnityEngine::UIElements::UIR::CommandFlags);
            ctor fn New(vertexDecl: crate::System::IntPtr, stencilState: crate::System::IntPtr);
            inst fn Reset();
            inst fn SetTexture(name: i32, texture: __il::Gc<crate::UnityEngine::Texture>, gpuDataOffset: i32, gpuData0: crate::UnityEngine::Vector4, gpuData1: crate::UnityEngine::Vector4);
            inst fn _ctor(vertexDecl: crate::System::IntPtr, stencilState: crate::System::IntPtr) = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
