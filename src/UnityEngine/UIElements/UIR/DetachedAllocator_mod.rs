use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+DetachedAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "DetachedAllocator", feature = "UnityEngine+UIElements+UIR+DetachedAllocator")]
    class DetachedAllocator: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub m_VertsPool: __il::Gc<crate::UnityEngine::UIElements::UIR::TempAllocator_1<crate::UnityEngine::UIElements::Vertex>>,
            pub m_IndexPool: __il::Gc<crate::UnityEngine::UIElements::UIR::TempAllocator_1<u16>>,
            pub m_MeshWriteDataPool: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::UIElements::MeshWriteData>>>,
            pub m_FillGradientMeshIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_FillGradients: __il::Gc<crate::System::Collections::Generic::List_1<crate::UnityEngine::UIElements::FillGradient>>,
            pub m_FillGradientDataCount: i32,
            pub m_FillTextureMeshIndices: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub m_FillTextures: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::Texture>>>,
            pub m_FillTextureDataCount: i32,
            pub m_MeshWriteDataCount: i32,
            pub m_Disposed: bool,
        }
        methods {
            inst fn Dispose_0() = "Dispose";
            inst fn Dispose__cordl_bool1(disposing: bool) = "Dispose";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
