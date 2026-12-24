use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+TextPreprocessor")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore", "TextPreprocessor", feature = "UnityEngine+TextCore+TextPreprocessor")]
    class TextPreprocessor: __il::Il2CppObject {
        methods {
            static fn GetStyle(textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>, hashCode: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>;
            static fn GetStyleHashCode(text: crate::System::ReadOnlySpan_1<__il::Il2CppChar>) -> i32;
            static fn PreProcessString(text: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, flags: crate::UnityEngine::TextCore::PreProcessFlags, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>);
            static fn ReplaceNobrTags(text: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn ReplaceStyleTags(text: __il::Gc<__il::Il2CppString>, textSettings: __il::Gc<crate::UnityEngine::TextCore::Text::TextSettings>) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
