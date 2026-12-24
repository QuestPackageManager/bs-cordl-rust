use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_LightTranslationGroup")]
cordl_type! {
    #[il2cpp("", "LightTranslationGroup", feature = "LightTranslationGroup")]
    class LightTranslationGroup: crate::GlobalNamespace::LightTransformGroup_3<__il::Gc<crate::GlobalNamespace::LightGroupTranslationXTransform>, __il::Gc<crate::GlobalNamespace::LightGroupTranslationYTransform>, __il::Gc<crate::GlobalNamespace::LightGroupTranslationZTransform>>, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IEditTimeValidated,
        }
        fields {
            pub _xTranslationLimits: crate::UnityEngine::Vector2,
            pub _yTranslationLimits: crate::UnityEngine::Vector2,
            pub _zTranslationLimits: crate::UnityEngine::Vector2,
            pub _xDistributionLimits: crate::UnityEngine::Vector2,
            pub _yDistributionLimits: crate::UnityEngine::Vector2,
            pub _zDistributionLimits: crate::UnityEngine::Vector2,
        }
        methods {
            ctor fn New();
            inst fn __Validate() -> bool;
            inst fn _ctor() = ".ctor";
            virtual(16) fn get_transformGroupType() -> crate::GlobalNamespace::LightTransformGroupType;
            inst fn get_xDistributionLimits() -> crate::UnityEngine::Vector2;
            inst fn get_xTranslationLimits() -> crate::UnityEngine::Vector2;
            inst fn get_yDistributionLimits() -> crate::UnityEngine::Vector2;
            inst fn get_yTranslationLimits() -> crate::UnityEngine::Vector2;
            inst fn get_zDistributionLimits() -> crate::UnityEngine::Vector2;
            inst fn get_zTranslationLimits() -> crate::UnityEngine::Vector2;
        }
    }
}
