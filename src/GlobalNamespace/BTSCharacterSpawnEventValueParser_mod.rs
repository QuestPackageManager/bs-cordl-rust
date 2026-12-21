use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacterSpawnEventValueParser")]
cordl_type! {
    #[il2cpp("", "BTSCharacterSpawnEventValueParser", feature = "BTSCharacterSpawnEventValueParser")]
    class BTSCharacterSpawnEventValueParser: __il::Il2CppObject {
        consts {
            kAlternativeMaterialMask: i32 = 65536i32;
            kAlternativeMaterialOffset: i32 = 16i32;
            kAnimationBitOffset: i32 = 8i32;
            kAnimationMask: i32 = 65280i32;
            kPrefabBitOffset: i32 = 0i32;
            kPrefabMask: i32 = 255i32;
        }
        methods {
            static fn GetAnimationId(value: i32) -> i32;
            static fn GetIsAlternativeMaterial(value: i32) -> bool;
            static fn GetPrefabId(value: i32) -> i32;
            static fn MergeValuesIntoOneInt(prefabId: i32, animationId: i32, isAlternativeMaterial: bool) -> i32;
        }
    }
}
