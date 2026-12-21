use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+UIR+MeshHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements.UIR", "MeshHandle", feature = "UnityEngine+UIElements+UIR+MeshHandle")]
    class MeshHandle: crate::UnityEngine::UIElements::UIR::LinkedPoolItem_1<__il::Gc<crate::UnityEngine::UIElements::UIR::MeshHandle>> {
        fields {
            pub allocVerts: crate::UnityEngine::UIElements::UIR::Alloc,
            pub allocIndices: crate::UnityEngine::UIElements::UIR::Alloc,
            pub triangleCount: u32,
            pub allocPage: __il::Gc<crate::UnityEngine::UIElements::UIR::Page>,
            pub allocTime: u32,
            pub updateAllocID: u32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
