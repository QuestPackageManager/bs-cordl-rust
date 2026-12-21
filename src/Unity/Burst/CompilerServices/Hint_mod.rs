use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Unity+Burst+CompilerServices+Hint")]
cordl_type! {
    #[il2cpp("Unity.Burst.CompilerServices", "Hint", feature = "Unity+Burst+CompilerServices+Hint")]
    class Hint: __il::Il2CppObject {
        methods {
            static fn Assume(condition: bool);
            static fn Likely(condition: bool) -> bool;
            static fn Unlikely(condition: bool) -> bool;
        }
    }
}
