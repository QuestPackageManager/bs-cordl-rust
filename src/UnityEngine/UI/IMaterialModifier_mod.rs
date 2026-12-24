use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_UnityEngine+UI+IMaterialModifier")]
cordl_type! {
    #[il2cpp("UnityEngine.UI", "IMaterialModifier", feature = "UnityEngine+UI+IMaterialModifier")]
    interface IMaterialModifier, contract = IMaterialModifier_Methods {
        methods {
            virtual(0) fn GetModifiedMaterial(baseMaterial: __il::Gc<crate::UnityEngine::Material>) -> __il::Gc<crate::UnityEngine::Material>;
        }
    }
}
