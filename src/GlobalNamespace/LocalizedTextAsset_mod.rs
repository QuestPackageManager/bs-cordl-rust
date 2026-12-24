use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalizedTextAsset")]
cordl_type! {
    #[il2cpp("", "LocalizedTextAsset", feature = "LocalizedTextAsset")]
    class LocalizedTextAsset: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _textInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LocalizedTextAsset_TextInfo>>>,
            pub _substituteLocalizationKey: __il::Gc<__il::Il2CppString>,
        }
        types {
            #[cfg(feature = "LocalizedTextAsset+TextInfo")]
            pub TextInfo = crate::GlobalNamespace::LocalizedTextAsset_TextInfo;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localizedText() -> __il::Gc<__il::Il2CppString>;
            inst fn get_textInfos() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LocalizedTextAsset_TextInfo>>>;
        }
    }
}
#[cfg(feature = "cordl_class_LocalizedTextAsset+TextInfo")]
cordl_type! {
    #[il2cpp("", "LocalizedTextAsset/TextInfo", feature = "LocalizedTextAsset+TextInfo")]
    class LocalizedTextAsset_TextInfo: __il::Il2CppObject {
        fields {
            pub language: crate::BGLib::Polyglot::LocalizationLanguage,
            pub localizedText: __il::Gc<crate::UnityEngine::TextAsset>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
