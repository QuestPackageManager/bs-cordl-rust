use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TreeInstance")]
cordl_type! {
    #[il2cpp("UnityEngine", "TreeInstance", feature = "UnityEngine+TreeInstance")]
    struct TreeInstance {
        fields {
            pub position: crate::UnityEngine::Vector3,
            pub widthScale: f32,
            pub heightScale: f32,
            pub rotation: f32,
            pub color: crate::UnityEngine::Color32,
            pub lightmapColor: crate::UnityEngine::Color32,
            pub prototypeIndex: i32,
            pub temporaryDistance: f32,
        }
    }
}
