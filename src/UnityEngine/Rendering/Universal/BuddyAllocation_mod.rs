use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+Rendering+Universal+BuddyAllocation")]
cordl_type! {
    #[il2cpp("UnityEngine.Rendering.Universal", "BuddyAllocation", feature = "UnityEngine+Rendering+Universal+BuddyAllocation")]
    struct BuddyAllocation {
        fields {
            pub level: i32,
            pub index: i32,
        }
        methods {
            inst fn _ctor(level: i32, index: i32) = ".ctor";
            inst fn get_index2D() -> crate::Unity::Mathematics::uint2;
        }
    }
}
