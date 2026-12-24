use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EnvironmentInfoSO")]
cordl_type! {
    #[il2cpp("", "EnvironmentInfoSO", feature = "EnvironmentInfoSO")]
    class EnvironmentInfoSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IEnvironmentInfo,
        }
        fields {
            pub _environmentName: __il::Gc<__il::Il2CppString>,
            pub _colorScheme: __il::Gc<crate::GlobalNamespace::ColorSchemeSO>,
            pub _serializedName: __il::Gc<__il::Il2CppString>,
            pub _tags: crate::GlobalNamespace::EnvironmentInfoSO_Tags,
            pub _environmentType: crate::GlobalNamespace::EnvironmentType,
            pub _environmentSizeData: __il::Gc<crate::GlobalNamespace::EnvironmentSizeData>,
            pub _environmentIntensityReductionOptions: __il::Gc<crate::GlobalNamespace::EnvironmentIntensityReductionOptions>,
            pub _environmentKeywords: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _lightGroups: __il::Gc<crate::GlobalNamespace::EnvironmentLightGroups>,
            pub _defaultLightshowAsset: __il::Gc<crate::UnityEngine::TextAsset>,
            pub _order: i32,
            pub _nextGroupId: i32,
        }
        consts {
            kEnvironmentScenesSuffix: &'static str = "Environment";
            kLightGroupSubDir: &'static str = "LightGroups";
        }
        types {
            #[cfg(feature = "EnvironmentInfoSO+Tags")]
            pub Tags = crate::GlobalNamespace::EnvironmentInfoSO_Tags;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_colorScheme() -> __il::Gc<crate::GlobalNamespace::ColorSchemeSO>;
            inst fn get_defaultLightshowAsset() -> __il::Gc<crate::UnityEngine::TextAsset>;
            inst fn get_environmentIntensityReductionOptions() -> __il::Gc<crate::GlobalNamespace::EnvironmentIntensityReductionOptions>;
            inst fn get_environmentKeywords() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
            inst fn get_environmentLightGroups() -> __il::Gc<crate::GlobalNamespace::IEnvironmentLightGroups>;
            inst fn get_environmentName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_environmentSceneName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_environmentSizeData() -> __il::Gc<crate::GlobalNamespace::EnvironmentSizeData>;
            inst fn get_environmentType() -> crate::GlobalNamespace::EnvironmentType;
            inst fn get_isBranded() -> bool;
            inst fn get_isInDevelopment() -> bool;
            inst fn get_order() -> i32;
            inst fn get_serializedName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_EnvironmentInfoSO+Tags")]
cordl_type! {
    #[il2cpp("", "EnvironmentInfoSO/Tags")]
    enum EnvironmentInfoSO_Tags: i32 {
        Branded = 1i32,
        InDevelopment = 2i32,
    }
}
