use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveStyleSO")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveStyleSO", feature = "MissionObjectiveStyleSO")]
    class MissionObjectiveStyleSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub titleTextStyle: __il::Gc<crate::GlobalNamespace::TextStyleSO>,
            pub titleColorStyle: __il::Gc<crate::GlobalNamespace::ColorStyleSO>,
            pub backgroundColorStyle: __il::Gc<crate::GlobalNamespace::ColorStyleSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
