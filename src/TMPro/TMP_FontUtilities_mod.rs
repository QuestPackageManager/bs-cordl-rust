use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TMPro+TMP_FontUtilities")]
cordl_type! {
    #[il2cpp("TMPro", "TMP_FontUtilities", feature = "TMPro+TMP_FontUtilities")]
    class TMP_FontUtilities: __il::Il2CppObject {
        methods {
            static fn SearchForCharacterInternal_List_1_1(fonts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>, unicode: u32, character: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_Character>>) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "SearchForCharacterInternal";
            static fn SearchForCharacterInternal_TMP_FontAsset0(font: __il::Gc<crate::TMPro::TMP_FontAsset>, unicode: u32, character: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_Character>>) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "SearchForCharacterInternal";
            static fn SearchForCharacter_List_1_1(fonts: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::TMPro::TMP_FontAsset>>>, unicode: u32, character: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_Character>>) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "SearchForCharacter";
            static fn SearchForCharacter_TMP_FontAsset0(font: __il::Gc<crate::TMPro::TMP_FontAsset>, unicode: u32, character: __il::ByRefMut<__il::Gc<crate::TMPro::TMP_Character>>) -> __il::Gc<crate::TMPro::TMP_FontAsset> = "SearchForCharacter";
        }
    }
}
