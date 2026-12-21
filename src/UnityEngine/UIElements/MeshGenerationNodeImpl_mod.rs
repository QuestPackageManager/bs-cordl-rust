use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshGenerationNodeImpl")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshGenerationNodeImpl", feature = "UnityEngine+UIElements+MeshGenerationNodeImpl")]
    class MeshGenerationNodeImpl: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_SelfHandle: crate::System::Runtime::InteropServices::GCHandle,
            pub m_ParentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>,
            pub m_EntryRecorder: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryRecorder>,
            pub _disposed_k__BackingField: bool,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            inst fn DrawGradients(vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, gradientsOwner: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            inst fn DrawMesh(vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, texture: __il::Gc<crate::UnityEngine::Texture>, textureOptions: crate::UnityEngine::UIElements::TextureOptions);
            inst fn GetNode(node: __il::ByRefMut<crate::UnityEngine::UIElements::MeshGenerationNode>);
            inst fn GetParentEntry() -> __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>;
            inst fn GetUnsafeNode(node: __il::ByRefMut<crate::UnityEngine::UIElements::UnsafeMeshGenerationNode>);
            inst fn Init(parentEntry: __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>, entryRecorder: __il::Gc<crate::UnityEngine::UIElements::UIR::EntryRecorder>, safe: bool);
            ctor fn New();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_disposed() -> bool;
            inst fn set_disposed(value: bool);
        }
    }
}
