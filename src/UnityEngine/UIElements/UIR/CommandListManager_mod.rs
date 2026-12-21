use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+CommandListManager")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "CommandListManager", feature = "UnityEngine+UIElements+UIR+CommandListManager")]
    class CommandListManager: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_VertexDecl: crate::System::IntPtr,
            pub m_DefaultStencilState: crate::System::IntPtr,
            pub m_CurrentIndex: u32,
            pub m_CommandListPool: __il::Gc<crate::System::Collections::Generic::Stack_1<__il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>>>,
            pub m_DefaultCommandList: __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>,
            pub m_CommandListsArray: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>>>>>,
            pub m_CurrentFrameCommandLists: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>>>,
            pub m_UIRenderersWithDrawCallData: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::UIRenderer>>>,
            pub m_TextureSlotCount: crate::UnityEngine::UIElements::TextureSlotCount,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn AdvanceFrame();
            inst fn BeginSerialize(textureSlotCount: crate::UnityEngine::UIElements::TextureSlotCount);
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn EndSerialize();
            inst fn GetOrCreateCommandList(owner: __il::Gc<crate::UnityEngine::UIElements::VisualElement>, material: __il::Gc<crate::UnityEngine::Material>, commandFlags: crate::UnityEngine::UIElements::UIR::CommandFlags) -> __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>;
            ctor fn New(vertexDecl: crate::System::IntPtr, defaultStencilState: crate::System::IntPtr);
            inst fn ResetUIRendererDrawCallData();
            inst fn _ctor(vertexDecl: crate::System::IntPtr, defaultStencilState: crate::System::IntPtr) = ".ctor";
            inst fn get_defaultCommandList() -> __il::Gc<crate::UnityEngine::UIElements::UIR::CommandList>;
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
