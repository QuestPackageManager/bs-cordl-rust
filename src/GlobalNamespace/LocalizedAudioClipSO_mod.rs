use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LocalizedAudioClipSO")]
cordl_type! {
    #[il2cpp("", "LocalizedAudioClipSO", feature = "LocalizedAudioClipSO")]
    class LocalizedAudioClipSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub _localizedAudioClipInfo: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LocalizedAudioClipSO_LocalizedAudioClipInfo>>>,
            pub _lastLocalizedAudioClipInfo: __il::Gc<crate::GlobalNamespace::LocalizedAudioClipSO_LocalizedAudioClipInfo>,
        }
        types {
            #[cfg(feature = "LocalizedAudioClipSO+LocalizedAudioClipInfo")]
            pub LocalizedAudioClipInfo = crate::GlobalNamespace::LocalizedAudioClipSO_LocalizedAudioClipInfo;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_localizedAudioClip() -> __il::Gc<crate::UnityEngine::AudioClip>;
        }
    }
}
#[cfg(feature = "cordl_class_LocalizedAudioClipSO+LocalizedAudioClipInfo")]
cordl_type! {
    #[il2cpp("", "LocalizedAudioClipSO/LocalizedAudioClipInfo", feature = "LocalizedAudioClipSO+LocalizedAudioClipInfo")]
    class LocalizedAudioClipSO_LocalizedAudioClipInfo: __il::Il2CppObject {
        fields {
            pub language: crate::BGLib::Polyglot::LocalizationLanguage,
            pub localizedAudioClip: __il::Gc<crate::UnityEngine::AudioClip>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
