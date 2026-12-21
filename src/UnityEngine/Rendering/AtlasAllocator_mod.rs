use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AtlasAllocator")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AtlasAllocator", feature = "UnityEngine+Rendering+AtlasAllocator")]
    class AtlasAllocator: __il::Il2CppObject {
        fields {
            pub m_Root: __il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>,
            pub m_Width: i32,
            pub m_Height: i32,
            pub powerOfTwoPadding: bool,
            pub m_NodePool: __il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<__il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>>>,
        }
        types {
            #[cfg(feature = "UnityEngine+Rendering+AtlasAllocator+AtlasNode")]
            pub AtlasNode = crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode;
        }
        methods {
            inst fn Allocate(result: __il::ByRefMut<crate::UnityEngine::Vector4>, width: i32, height: i32) -> bool;
            ctor fn New(width: i32, height: i32, potPadding: bool);
            inst fn Reset();
            inst fn _ctor(width: i32, height: i32, potPadding: bool) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Rendering+AtlasAllocator+AtlasNode")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering", "AtlasAllocator/AtlasNode", feature = "UnityEngine+Rendering+AtlasAllocator+AtlasNode")]
    class AtlasAllocator_AtlasNode: __il::Il2CppObject {
        fields {
            pub m_RightChild: __il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>,
            pub m_BottomChild: __il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>,
            pub m_Rect: crate::UnityEngine::Vector4,
        }
        methods {
            inst fn Allocate(pool: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<__il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>>>>, width: i32, height: i32, powerOfTwoPadding: bool) -> __il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>;
            ctor fn New();
            inst fn Release(pool: __il::ByRefMut<__il::Gc<crate::UnityEngine::Rendering::ObjectPool_1<__il::Gc<crate::UnityEngine::Rendering::AtlasAllocator_AtlasNode>>>>);
            inst fn _ctor() = ".ctor";
        }
    }
}
