use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextUtilities")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextUtilities", feature = "UnityEngine+TextCore+Text+TextUtilities")]
    class TextUtilities: __il::Il2CppObject {
        methods {
            static fn GetHashCodeCaseInSensitive(s: __il::Gc<__il::Il2CppString>) -> i32;
            static fn GetTextFontWeightIndex(fontWeight: crate::UnityEngine::TextCore::Text::TextFontWeight) -> i32;
            static fn ToUpperFast(c: __il::Il2CppChar) -> __il::Il2CppChar;
        }
    }
}
