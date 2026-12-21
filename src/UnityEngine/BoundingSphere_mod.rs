use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+BoundingSphere")]
cordl_type! {
    #[il2cpp("UnityEngine", "BoundingSphere", feature = "UnityEngine+BoundingSphere")]
    struct BoundingSphere {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub radius: f32,
        }
    }
}
