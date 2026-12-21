use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+EntryRecorder")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "EntryRecorder", feature = "UnityEngine+UIElements+UIR+EntryRecorder")]
    class EntryRecorder: __il::Il2CppObject {
        fields {
            pub m_EntryPool: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryPool>,
        }
        methods {
            static fn Append(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, entry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            static fn AppendMeshEntry(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, entry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn BeginStencilMask(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn CutRenderChain(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn DrawChildren(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn DrawGradients(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, gradientsOwner: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            inst fn DrawImmediate(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, callback: __il::Gc<crate::System::Action>, cullingEnabled: bool);
            inst fn DrawMesh_TextureId__cordl_bool1(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, textureId: crate::UnityEngine::UIElements::TextureId, isPremultiplied: bool) = "DrawMesh";
            inst fn DrawMesh_Texture_TextureOptions0(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, texture: __il::Gc<crate::UnityEngine::Texture>, textureOptions: crate::UnityEngine::UIElements::TextureOptions) = "DrawMesh";
            inst fn DrawRasterText(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, texture: __il::Gc<crate::UnityEngine::Texture>, multiChannel: bool);
            inst fn DrawSdfText(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, texture: __il::Gc<crate::UnityEngine::Texture>, scale: f32, sharpness: f32);
            inst fn EndStencilMask(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn InsertPlaceholder(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>) -> __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>;
            ctor fn New(entryPool: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryPool>);
            inst fn PopClippingRect(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PopDefaultMaterial(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PopGroupMatrix(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PopScissors(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PopStencilMask(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PushClippingRect(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PushDefaultMaterial(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, matDef: crate::UnityEngine::UIElements::MaterialDefinition);
            inst fn PushGroupMatrix(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn PushScissors(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>);
            inst fn _ctor(entryPool: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryPool>) = ".ctor";
        }
    }
}
