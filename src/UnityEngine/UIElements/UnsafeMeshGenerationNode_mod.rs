use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UnsafeMeshGenerationNode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "UnsafeMeshGenerationNode", feature = "UnityEngine+UIElements+UnsafeMeshGenerationNode")]
    struct UnsafeMeshGenerationNode {
        fields {
            pub m_Handle: crate::System::Runtime::InteropServices::GCHandle,
        }
        methods {
            static fn Create(handle: crate::System::Runtime::InteropServices::GCHandle, node: __il::ByRefMut<crate::UnityEngine::UIElements::UnsafeMeshGenerationNode>);
            inst fn DrawGradientsInternal(vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, gradientsOwner: __il::Gc<crate::UnityEngine::UIElements::VectorImage>);
            inst fn DrawMesh(vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, texture: __il::Gc<crate::UnityEngine::Texture>);
            inst fn DrawMeshInternal(vertices: crate::Unity::Collections::NativeSlice_1<crate::UnityEngine::UIElements::Vertex>, indices: crate::Unity::Collections::NativeSlice_1<u16>, texture: __il::Gc<crate::UnityEngine::Texture>, skipAtlas: bool);
            inst fn GetManaged() -> __il::Gc<crate::UnityEngine::UIElements::MeshGenerationNodeImpl>;
            inst fn GetParentEntry() -> __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>;
        }
    }
}
