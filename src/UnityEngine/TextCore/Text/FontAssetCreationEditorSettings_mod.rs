use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+FontAssetCreationEditorSettings")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "FontAssetCreationEditorSettings", feature = "UnityEngine+TextCore+Text+FontAssetCreationEditorSettings")]
    struct FontAssetCreationEditorSettings {
        fields {
            pub sourceFontFileGUID: __il::Gc<__il::Il2CppString>,
            pub faceIndex: i32,
            pub pointSizeSamplingMode: i32,
            pub pointSize: f32,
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
    }
}
