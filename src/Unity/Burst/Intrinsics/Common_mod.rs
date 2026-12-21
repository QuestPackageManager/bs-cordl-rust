use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+Intrinsics+Common")]
cordl_type! {
    #[il2cpp("Unity.Burst.Intrinsics", "Common", feature = "Unity+Burst+Intrinsics+Common")]
    class Common: __il::Il2CppObject {
        methods {
            static fn Pause();
            static fn umul128(x: u64, y: u64, high: __il::ByRefMut<u64>) -> u64;
        }
    }
}
