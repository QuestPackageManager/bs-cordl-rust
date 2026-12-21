use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+ProBuilder+VertexPickerEntry")]
cordl_type! {
    #[il2cpp("UnityEngine.ProBuilder", "VertexPickerEntry", feature = "UnityEngine+ProBuilder+VertexPickerEntry")]
    struct VertexPickerEntry {
        fields {
            pub mesh: __il::Gc<crate::UnityEngine::ProBuilder::ProBuilderMesh>,
            pub vertex: i32,
            pub screenDistance: f32,
            pub worldPosition: crate::UnityEngine::Vector3,
        }
    }
}
