use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+MeshLodRange")]
cordl_type! {
    #[il2cpp("UnityEngine", "MeshLodRange", feature = "UnityEngine+MeshLodRange")]
    struct MeshLodRange {
        fields {
            pub m_IndexStart: u32,
            pub m_IndexCount: u32,
        }
        methods {
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
