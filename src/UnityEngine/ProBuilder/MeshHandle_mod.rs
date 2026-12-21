use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+MeshHandle")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "MeshHandle", feature = "UnityEngine+ProBuilder+MeshHandle")]
    class MeshHandle: __il::Il2CppObject {
        fields {
            pub m_Transform: __il::Gc<crate::UnityEngine::Transform>,
            pub m_Mesh: __il::Gc<crate::UnityEngine::Mesh>,
        }
        methods {
            inst fn DrawMeshNow(submeshIndex: i32);
            ctor fn New(transform: __il::Gc<crate::UnityEngine::Transform>, mesh: __il::Gc<crate::UnityEngine::Mesh>);
            inst fn _ctor(transform: __il::Gc<crate::UnityEngine::Transform>, mesh: __il::Gc<crate::UnityEngine::Mesh>) = ".ctor";
            inst fn get_mesh() -> __il::Gc<crate::UnityEngine::Mesh>;
        }
    }
}
