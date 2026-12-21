use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Tetrahedron")]
cordl_type! {
    #[il2cpp("UnityEngine", "Tetrahedron", feature = "UnityEngine+Tetrahedron")]
    struct Tetrahedron {
        fields {
            pub indices: crate::UnityEngine::Tetrahedron__indices_e__FixedBuffer,
            pub neighbors: crate::UnityEngine::Tetrahedron__neighbors_e__FixedBuffer,
            pub matrix: crate::UnityEngine::Matrix3x4f,
            pub isValid: bool,
        }
        types {
            #[cfg(feature = "UnityEngine+Tetrahedron+_indices_e__FixedBuffer")]
            pub _indices_e__FixedBuffer = crate::UnityEngine::Tetrahedron__indices_e__FixedBuffer;
            #[cfg(feature = "UnityEngine+Tetrahedron+_neighbors_e__FixedBuffer")]
            pub _neighbors_e__FixedBuffer = crate::UnityEngine::Tetrahedron__neighbors_e__FixedBuffer;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Tetrahedron+_indices_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "Tetrahedron/<indices>e__FixedBuffer", feature = "UnityEngine+Tetrahedron+_indices_e__FixedBuffer")]
    struct Tetrahedron__indices_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<12, u8>,
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+Tetrahedron+_neighbors_e__FixedBuffer")]
cordl_type! {
    #[il2cpp("UnityEngine", "Tetrahedron/<neighbors>e__FixedBuffer", feature = "UnityEngine+Tetrahedron+_neighbors_e__FixedBuffer")]
    struct Tetrahedron__neighbors_e__FixedBuffer, default = zeroed {
        fields {
            pub FixedElementField: i32,
            __cordl_padding: crate::__cordl::Padding<12, u8>,
        }
    }
}
