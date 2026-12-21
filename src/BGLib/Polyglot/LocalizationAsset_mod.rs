use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BGLib+Polyglot+LocalizationAsset")]
cordl_type! {
    #[il2cpp("BGLib.Polyglot", "LocalizationAsset", feature = "BGLib+Polyglot+LocalizationAsset")]
    class LocalizationAsset: __il::Il2CppObject {
        fields {
            pub textAsset: __il::Gc<crate::UnityEngine::TextAsset>,
        }
        methods {
            ctor fn New(textAsset: __il::Gc<crate::UnityEngine::TextAsset>);
            inst fn _ctor(textAsset: __il::Gc<crate::UnityEngine::TextAsset>) = ".ctor";
            inst fn get_TextAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
        }
    }
}
