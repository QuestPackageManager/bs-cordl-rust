use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Timeline+IntervalTreeNode")]
cordl_type! {
    #[il2cpp("UnityEngine.Timeline", "IntervalTreeNode", feature = "UnityEngine+Timeline+IntervalTreeNode")]
    struct IntervalTreeNode {
        fields {
            pub center: i64,
            pub first: i32,
            pub last: i32,
            pub left: i32,
            pub right: i32,
        }
    }
}
