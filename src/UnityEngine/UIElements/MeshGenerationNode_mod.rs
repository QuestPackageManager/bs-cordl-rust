use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+MeshGenerationNode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "MeshGenerationNode", feature = "UnityEngine+UIElements+MeshGenerationNode")]
    struct MeshGenerationNode {
        fields {
            pub m_UnsafeNode: crate::UnityEngine::UIElements::UnsafeMeshGenerationNode,
        }
        methods {
            static fn Create(handle: crate::System::Runtime::InteropServices::GCHandle, node: __il::ByRefMut<crate::UnityEngine::UIElements::MeshGenerationNode>);
            inst fn GetParentEntry() -> __il::Gc<crate::UnityEngine::UIElements::UIR::Entry>;
        }
    }
}
