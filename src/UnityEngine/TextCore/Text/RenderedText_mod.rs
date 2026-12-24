use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+RenderedText")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "RenderedText", feature = "UnityEngine+TextCore+Text+RenderedText")]
    struct RenderedText {
        implements {
            crate::System::IEquatable_1<__il::Gc<__il::Il2CppString>>,
            crate::System::IEquatable_1<crate::UnityEngine::TextCore::Text::RenderedText>,
        }
        fields {
            pub value: __il::Gc<__il::Il2CppString>,
            pub valueStart: i32,
            pub valueLength: i32,
            pub suffix: __il::Gc<__il::Il2CppString>,
            pub repeat: __il::Il2CppChar,
            pub repeatCount: i32,
        }
        types {
            #[cfg(feature = "UnityEngine+TextCore+Text+RenderedText+Enumerator")]
            pub Enumerator = crate::UnityEngine::TextCore::Text::RenderedText_Enumerator;
        }
        methods {
            inst fn CreateString() -> __il::Gc<__il::Il2CppString>;
            virtual(0) fn Equals_Il2CppObject2(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Il2CppString1(other: __il::Gc<__il::Il2CppString>) -> bool = "Equals";
            inst fn Equals_RenderedText0(other: crate::UnityEngine::TextCore::Text::RenderedText) -> bool = "Equals";
            inst fn GetEnumerator() -> crate::UnityEngine::TextCore::Text::RenderedText_Enumerator;
            virtual(2) fn GetHashCode() -> i32;
            inst fn _ctor_Il2CppChar_i32_Il2CppString3(repeat: __il::Il2CppChar, repeatCount: i32, suffix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString0(value: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString1(value: __il::Gc<__il::Il2CppString>, suffix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_i32_i32_Il2CppString2(value: __il::Gc<__il::Il2CppString>, start: i32, length: i32, suffix: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn get_CharacterCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+RenderedText+Enumerator")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "RenderedText/Enumerator", feature = "UnityEngine+TextCore+Text+RenderedText+Enumerator")]
    struct RenderedText_Enumerator {
        fields {
            pub m_Source: crate::UnityEngine::TextCore::Text::RenderedText,
            pub m_Stage: i32,
            pub m_StageIndex: i32,
            pub m_Current: __il::Il2CppChar,
        }
        methods {
            inst fn MoveNext() -> bool;
            inst fn _ctor(source: __il::ByRef<crate::UnityEngine::TextCore::Text::RenderedText>) = ".ctor";
            inst fn get_Current() -> __il::Il2CppChar;
        }
    }
}
