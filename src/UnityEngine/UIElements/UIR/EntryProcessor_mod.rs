use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryProcessor")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryProcessor", feature = "UnityEngine+UIElements+UIR+EntryProcessor")]
    class EntryProcessor: __il::Il2CppObject {
        fields {
            pub m_PreProcessor: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryPreProcessor>,
            pub m_RenderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>,
            pub m_CurrentElement: __il::Gc<crate::UnityEngine::UIElements::VisualElement>,
            pub m_MaskDepth: i32,
            pub m_MaskDepthPopped: i32,
            pub m_MaskDepthPushed: i32,
            pub m_StencilRef: i32,
            pub m_StencilRefPopped: i32,
            pub m_StencilRefPushed: i32,
            pub m_ClipRectId: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub m_ClipRectIdPopped: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub m_ClipRectIdPushed: crate::UnityEngine::UIElements::UIR::BMPAlloc,
            pub m_IsDrawingMask: bool,
            pub m_MaskMeshes: __il::Gc<crate::System::Collections::Generic::Stack_1<crate::UnityEngine::UIElements::UIR::EntryProcessor_MaskMesh>>,
            pub m_VertexDataComputed: bool,
            pub m_Transform: crate::UnityEngine::Matrix4x4,
            pub m_TransformData: crate::UnityEngine::Color32,
            pub m_OpacityData: crate::UnityEngine::Color32,
            pub m_TextCoreSettingsPage: crate::UnityEngine::Color32,
            pub m_Mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>,
            pub m_Verts: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>,
            pub m_Indices: crate::Unity::Collections::NativeSlice_1<u16>,
            pub m_IndexOffset: u16,
            pub m_AllocVertexCount: i32,
            pub m_AllocIndex: i32,
            pub m_VertsFilled: i32,
            pub m_IndicesFilled: i32,
            pub m_RenderType: crate::UnityEngine::UIElements::UIR::VertexFlags,
            pub m_RemapUVs: bool,
            pub m_AtlasRect: crate::UnityEngine::Rect,
            pub m_GradientSettingIndexOffset: i32,
            pub m_IsTail: bool,
            pub m_FirstCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub m_LastCommand: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub _firstHeadCommand_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub _lastHeadCommand_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub _firstTailCommand_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
            pub _lastTailCommand_k__BackingField: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>,
        }
        types {
            #[cfg(feature = "UnityEngine+UIElements+UIR+EntryProcessor+MaskMesh")]
            pub MaskMesh = crate::UnityEngine::UIElements::UIR::EntryProcessor_MaskMesh;
        }
        methods {
            inst fn AppendCommand(next: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn ClearReferences();
            static fn CreateBlitShader(colorConversion: f32) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn CreateMeshDrawCommand(mesh: __il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>, indexCount: i32, indexOffset: i32, material: __il::Gc<crate::UnityEngine::Material>, texture: crate::UnityEngine::UIElements::TextureId) -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn DrawReverseMask();
            static fn GetBlitMaterial(mode: crate::UnityEngine::UIElements::VisualElement_RenderTargetMode) -> __il::Gc<crate::UnityEngine::Material>;
            inst fn Init(root: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, renderChain: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChain>, ve: __il::Gc<crate::UnityEngine::UIElements::VisualElement>);
            ctor fn New();
            inst fn ProcessFirstAlloc(allocList: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::UIR::EntryPreProcessor_AllocSize>>, mesh: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>);
            inst fn ProcessHead();
            inst fn ProcessMeshEntry(entry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, textureId: crate::UnityEngine::UIElements::TextureId);
            inst fn ProcessNextAlloc();
            inst fn ProcessRange(first: i32, last: i32);
            inst fn ProcessTail();
            static fn UpdateOrAllocate(data: __il::ByRefMut<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>>, vertexCount: i32, indexCount: i32, device: __il::Gc<crate::UnityEngine::UIElements::UIR::UIRenderDevice>, verts: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>>, indices: __il::ByRefMut<crate::Unity::Collections::NativeSlice_1<u16>>, indexOffset: __il::ByRefMut<u16>, stats: __il::ByRefMut<crate::UnityEngine::UIElements::UIR::ChainBuilderStats>);
            inst fn _ctor() = ".ctor";
            inst fn get_firstHeadCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn get_firstTailCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn get_lastHeadCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn get_lastTailCommand() -> __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>;
            inst fn set_firstHeadCommand(value: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn set_firstTailCommand(value: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn set_lastHeadCommand(value: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
            inst fn set_lastTailCommand(value: __il::Gc<crate::UnityEngine::UIElements::UIR::RenderChainCommand>);
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryProcessor+MaskMesh")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryProcessor/MaskMesh", feature = "UnityEngine+UIElements+UIR+EntryProcessor+MaskMesh")]
    struct EntryProcessor_MaskMesh {
        fields {
            pub vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>,
            pub indices: crate::Unity::Collections::NativeSlice_1<u16>,
            pub indexOffset: i32,
        }
    }
}
