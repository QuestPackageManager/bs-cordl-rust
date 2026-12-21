use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UIElements+ColliderUpdateMode")]
cordl_type! {
    #[il2cpp("UnityEngine.UIElements", "ColliderUpdateMode")]
    enum ColliderUpdateMode: i32 {
        Keep = 1i32,
        MatchBoundingBox = 0i32,
        MatchDocumentRect = 2i32,
    }
}
