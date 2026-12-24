use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveTypeSO")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveTypeSO", feature = "MissionObjectiveTypeSO")]
    class MissionObjectiveTypeSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _objectiveName: __il::Gc<__il::Il2CppString>,
            pub _noConditionValue: bool,
            pub _objectiveValueFormater: __il::Gc<crate::GlobalNamespace::ObjectiveValueFormatterSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_noConditionValue() -> bool;
            inst fn get_objectiveName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_objectiveNameLocalized() -> __il::Gc<__il::Il2CppString>;
            inst fn get_objectiveValueFormater() -> __il::Gc<crate::GlobalNamespace::ObjectiveValueFormatterSO>;
        }
    }
}
