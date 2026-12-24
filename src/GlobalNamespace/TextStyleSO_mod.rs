use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_TextStyleSO")]
cordl_type! {
    #[il2cpp("", "TextStyleSO", feature = "TextStyleSO")]
    class TextStyleSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _textStyle: __il::Gc<crate::GlobalNamespace::TextStyle>,
            pub _languageOverrides: __il::Gc<crate::BGLib::UnityExtension::SerializableDictionary_2<crate::BGLib::Polyglot::LocalizationLanguage, __il::Gc<crate::GlobalNamespace::TextStyle>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_languageOverrides() -> __il::Gc<crate::BGLib::UnityExtension::SerializableDictionary_2<crate::BGLib::Polyglot::LocalizationLanguage, __il::Gc<crate::GlobalNamespace::TextStyle>>>;
            inst fn get_textStyle() -> __il::Gc<crate::GlobalNamespace::IReadOnlyTextStyle>;
        }
    }
}
