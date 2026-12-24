use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+TextCore+Text+TextStyleSheet")]
cordl_type! {
    #[il2cpp("UnityEngine.TextCore.Text", "TextStyleSheet", feature = "UnityEngine+TextCore+Text+TextStyleSheet")]
    class TextStyleSheet: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub m_StyleList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>>>,
            pub m_StyleLookupDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<i32, __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>>>,
            pub styleLookupLock: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            inst fn GetStyle_Il2CppString1(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle> = "GetStyle";
            inst fn GetStyle_i32_0(hashCode: i32) -> __il::Gc<crate::UnityEngine::TextCore::Text::TextStyle> = "GetStyle";
            inst fn LoadStyleDictionaryInternal();
            ctor fn New();
            inst fn RefreshStyles();
            inst fn Reset();
            inst fn _ctor() = ".ctor";
            inst fn get_styles() -> __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::UnityEngine::TextCore::Text::TextStyle>>>;
        }
    }
}
