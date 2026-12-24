use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifierParamsSO")]
cordl_type! {
    #[il2cpp("", "GameplayModifierParamsSO", feature = "GameplayModifierParamsSO")]
    class GameplayModifierParamsSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _modifierNameLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _descriptionLocalizationKey: __il::Gc<__il::Il2CppString>,
            pub _icon: __il::Gc<crate::UnityEngine::Sprite>,
            pub _mutuallyExclusives: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>,
            pub _requires: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>,
            pub _requiredBy: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>,
            pub _multiplier: f32,
            pub _multiplierConditionallyValid: bool,
            pub _isInBeta: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_descriptionLocalizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_icon() -> __il::Gc<crate::UnityEngine::Sprite>;
            inst fn get_isInBeta() -> bool;
            inst fn get_modifierNameLocalizationKey() -> __il::Gc<__il::Il2CppString>;
            inst fn get_multiplier() -> f32;
            inst fn get_multiplierConditionallyValid() -> bool;
            inst fn get_mutuallyExclusives() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>;
            inst fn get_requiredBy() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>;
            inst fn get_requires() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::GameplayModifierParamsSO>>>;
        }
    }
}
