use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+SortingLayer")]
cordl_type! {
    #[il2cpp("UnityEngine", "SortingLayer", feature = "UnityEngine+SortingLayer")]
    struct SortingLayer {
        fields {
            pub m_Id: i32,
        }
        methods {
            static fn GetLayerValueFromID(id: i32) -> i32;
        }
    }
}
