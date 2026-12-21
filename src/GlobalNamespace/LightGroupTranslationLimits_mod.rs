use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightGroupTranslationLimits")]
cordl_type! {
    #[il2cpp("", "LightGroupTranslationLimits", feature = "LightGroupTranslationLimits")]
    class LightGroupTranslationLimits: __il::Il2CppObject {
        fields {
            pub _translationLimits: crate::UnityEngine::Vector2,
            pub _distributionLimits: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_distributionLimits() -> crate::UnityEngine::Vector2;
            inst fn get_translationLimits() -> crate::UnityEngine::Vector2;
        }
    }
}
