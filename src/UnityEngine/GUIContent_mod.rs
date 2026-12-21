use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+GUIContent")]
cordl_type! {
    #[il2cpp("UnityEngine", "GUIContent", feature = "UnityEngine+GUIContent")]
    class GUIContent: __il::Il2CppObject {
        fields {
            pub m_Text: __il::Gc<__il::Il2CppString>,
            pub m_Image: __il::Gc<crate::UnityEngine::Texture>,
            pub m_Tooltip: __il::Gc<__il::Il2CppString>,
            pub m_TextWithWhitespace: __il::Gc<__il::Il2CppString>,
            pub OnTextChanged: __il::Gc<crate::System::Action>,
        }
        methods {
            static fn ClearStaticCache();
            ctor fn New_0();
            ctor fn New_GUIContent4(src: __il::Gc<crate::UnityEngine::GUIContent>);
            ctor fn New_Il2CppString1(text: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Il2CppString2(text: __il::Gc<__il::Il2CppString>, tooltip: __il::Gc<__il::Il2CppString>);
            ctor fn New_Il2CppString_Texture_Il2CppString3(text: __il::Gc<__il::Il2CppString>, image: __il::Gc<crate::UnityEngine::Texture>, tooltip: __il::Gc<__il::Il2CppString>);
            inst fn SetTextWithoutNotify(value: __il::Gc<__il::Il2CppString>);
            static fn Temp(t: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::GUIContent>;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GUIContent4(src: __il::Gc<crate::UnityEngine::GUIContent>) = ".ctor";
            inst fn _ctor_Il2CppString1(text: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString2(text: __il::Gc<__il::Il2CppString>, tooltip: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn _ctor_Il2CppString_Texture_Il2CppString3(text: __il::Gc<__il::Il2CppString>, image: __il::Gc<crate::UnityEngine::Texture>, tooltip: __il::Gc<__il::Il2CppString>) = ".ctor";
            inst fn add_OnTextChanged(value: __il::Gc<crate::System::Action>);
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textWithWhitespace() -> __il::Gc<__il::Il2CppString>;
            inst fn get_tooltip() -> __il::Gc<__il::Il2CppString>;
            inst fn remove_OnTextChanged(value: __il::Gc<crate::System::Action>);
            inst fn set_image(value: __il::Gc<crate::UnityEngine::Texture>);
            inst fn set_text(value: __il::Gc<__il::Il2CppString>);
            inst fn set_textWithWhitespace(value: __il::Gc<__il::Il2CppString>);
            inst fn set_tooltip(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
