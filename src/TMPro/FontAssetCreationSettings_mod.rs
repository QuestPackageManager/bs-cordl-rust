use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+FontAssetCreationSettings")]
cordl_type! {
    #[il2cpp("TMPro", "FontAssetCreationSettings", feature = "TMPro+FontAssetCreationSettings")]
    struct FontAssetCreationSettings {
        fields {
            pub sourceFontFileName: __il::Gc<__il::Il2CppString>,
            pub sourceFontFileGUID: __il::Gc<__il::Il2CppString>,
            pub faceIndex: i32,
            pub pointSizeSamplingMode: i32,
            pub pointSize: i32,
            pub padding: i32,
            pub paddingMode: i32,
            pub packingMode: i32,
            pub atlasWidth: i32,
            pub atlasHeight: i32,
            pub characterSetSelectionMode: i32,
            pub characterSequence: __il::Gc<__il::Il2CppString>,
            pub referencedFontAssetGUID: __il::Gc<__il::Il2CppString>,
            pub referencedTextAssetGUID: __il::Gc<__il::Il2CppString>,
            pub fontStyle: i32,
            pub fontStyleModifier: f32,
            pub renderMode: i32,
            pub includeFontFeatures: bool,
        }
        methods {
            inst fn _ctor(sourceFontFileGUID: __il::Gc<__il::Il2CppString>, pointSize: i32, pointSizeSamplingMode: i32, padding: i32, packingMode: i32, atlasWidth: i32, atlasHeight: i32, characterSelectionMode: i32, characterSet: __il::Gc<__il::Il2CppString>, renderMode: i32) = ".ctor";
        }
    }
}
