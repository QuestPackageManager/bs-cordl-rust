use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LevelFailedTextOverride")]
cordl_type! {
    #[il2cpp("", "LevelFailedTextOverride", feature = "LevelFailedTextOverride")]
    class LevelFailedTextOverride: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _perLanguageOverrides: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LevelFailedTextOverride_LanguageOverride>>>,
            pub _beatmapLevelPacks: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelPackSO>>>>>,
            pub _beatmapLevels: __il::Gc<__il::Il2CppArray<__il::Gc<crate::UnityEngine::AddressableAssets::AssetReferenceT_1<__il::Gc<crate::GlobalNamespace::BeatmapLevelSO>>>>>,
            pub _levelFailedTextEffect: __il::Gc<crate::GlobalNamespace::LevelFailedText>,
            pub _beatmapKey: crate::GlobalNamespace::BeatmapKey,
        }
        types {
            #[cfg(feature = "LevelFailedTextOverride+LanguageOverride")]
            pub LanguageOverride = crate::GlobalNamespace::LevelFailedTextOverride_LanguageOverride;
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_LevelFailedTextOverride+LanguageOverride")]
cordl_type! {
    #[il2cpp("", "LevelFailedTextOverride/LanguageOverride", feature = "LevelFailedTextOverride+LanguageOverride")]
    class LevelFailedTextOverride_LanguageOverride: __il::Il2CppObject {
        fields {
            pub _language: crate::BGLib::Polyglot::LocalizationLanguage,
            pub _overrideText: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_language() -> crate::BGLib::Polyglot::LocalizationLanguage;
            inst fn get_overrideText() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
