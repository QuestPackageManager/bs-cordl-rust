use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_CreditsSetupSO")]
cordl_type! {
    #[il2cpp("", "CreditsSetupSO", feature = "CreditsSetupSO")]
    class CreditsSetupSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub normalTextPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub normalLocalizedTextPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub titleTextPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub titleLocalizedTextPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub headerTextPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub headerLocalizedTextPrefab: __il::Gc<crate::UnityEngine::GameObject>,
            pub columnCount: i32,
            pub spaceHeight: f32,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
