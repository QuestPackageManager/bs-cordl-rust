use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+RandomizeAvatarColorMap")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "RandomizeAvatarColorMap", feature = "BeatSaber+BeatAvatarSDK+RandomizeAvatarColorMap")]
    class RandomizeAvatarColorMap: __il::Il2CppObject {
        fields {
            pub _totalIndices_k__BackingField: i32,
            pub _colorIndices_k__BackingField: __il::Gc<__il::Il2CppArray<i32>>,
        }
        methods {
            ctor fn New(headTopPrimaryColorIndex: i32, headTopSecondaryColorIndex: i32, glassesColorIndex: i32, facialHairColorIndex: i32, handsColorIndex: i32, clothesPrimaryColorIndex: i32, clothesSecondaryColorIndex: i32, clothesDetailColorIndex: i32);
            inst fn _ctor(headTopPrimaryColorIndex: i32, headTopSecondaryColorIndex: i32, glassesColorIndex: i32, facialHairColorIndex: i32, handsColorIndex: i32, clothesPrimaryColorIndex: i32, clothesSecondaryColorIndex: i32, clothesDetailColorIndex: i32) = ".ctor";
            inst fn get_colorIndices() -> __il::Gc<__il::Il2CppArray<i32>>;
            inst fn get_totalIndices() -> i32;
        }
    }
}
