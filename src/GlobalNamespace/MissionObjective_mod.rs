use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjective")]
cordl_type! {
    #[il2cpp("", "MissionObjective", feature = "MissionObjective")]
    class MissionObjective: __il::Il2CppObject {
        fields {
            pub _type: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>,
            pub _referenceValueComparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType,
            pub _referenceValue: i32,
        }
        types {
            #[cfg(feature = "MissionObjective+ReferenceValueComparisonType")]
            pub ReferenceValueComparisonType = crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType;
        }
        methods {
            virtual(0) fn Equals(obj: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            ctor fn New(_cordl_type: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>, referenceValueComparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType, referenceValue: i32);
            inst fn _ctor(_cordl_type: __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>, referenceValueComparisonType: crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType, referenceValue: i32) = ".ctor";
            inst fn get_referenceValue() -> i32;
            inst fn get_referenceValueComparisonType() -> crate::GlobalNamespace::MissionObjective_ReferenceValueComparisonType;
            inst fn get_type() -> __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>;
            static fn op_Equality(obj1: __il::Gc<crate::GlobalNamespace::MissionObjective>, obj2: __il::Gc<crate::GlobalNamespace::MissionObjective>) -> bool;
            static fn op_Inequality(obj1: __il::Gc<crate::GlobalNamespace::MissionObjective>, obj2: __il::Gc<crate::GlobalNamespace::MissionObjective>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_MissionObjective+ReferenceValueComparisonType")]
cordl_type! {
    #[il2cpp("", "MissionObjective/ReferenceValueComparisonType")]
    enum MissionObjective_ReferenceValueComparisonType: i32 {
        Equal = 1i32,
        Max = 2i32,
        Min = 3i32,
        None = 0i32,
    }
}
