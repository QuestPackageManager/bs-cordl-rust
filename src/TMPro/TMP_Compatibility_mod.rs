use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_Compatibility")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Compatibility", feature = "TMPro+TMP_Compatibility")]
    class TMP_Compatibility: __il::Il2CppObject {
        types {
            #[cfg(feature = "TMPro+TMP_Compatibility+AnchorPositions")]
            pub AnchorPositions = crate::TMPro::TMP_Compatibility_AnchorPositions;
        }
        methods {
            static fn ConvertTextAlignmentEnumValues(oldValue: crate::TMPro::TextAlignmentOptions) -> crate::TMPro::TextAlignmentOptions;
        }
    }
}
#[cfg(feature = "cordl_class_TMPro+TMP_Compatibility+AnchorPositions")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_Compatibility/AnchorPositions")]
    enum TMP_Compatibility_AnchorPositions: i32 {
        BaseLine = 9i32,
        Bottom = 7i32,
        BottomLeft = 6i32,
        BottomRight = 8i32,
        Center = 4i32,
        Left = 3i32,
        None = 10i32,
        Right = 5i32,
        Top = 1i32,
        TopLeft = 0i32,
        TopRight = 2i32,
    }
}
