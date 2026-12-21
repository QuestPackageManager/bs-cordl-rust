use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+HumanTrait")]
cordl_type! {
    #[il2cpp("UnityEngine", "HumanTrait", feature = "UnityEngine+HumanTrait")]
    class HumanTrait: __il::Il2CppObject {
        methods {
            static fn GetBoneIndexFromMono(humanId: i32) -> i32;
        }
    }
}
