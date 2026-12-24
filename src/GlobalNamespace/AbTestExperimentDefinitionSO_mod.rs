use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AbTestExperimentDefinitionSO")]
cordl_type! {
    #[il2cpp("", "AbTestExperimentDefinitionSO", feature = "AbTestExperimentDefinitionSO")]
    class AbTestExperimentDefinitionSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _experimentName: __il::Gc<__il::Il2CppString>,
            pub _test1GroupSize: f32,
            pub _test2GroupSize: f32,
            pub _controlGroupSize: f32,
            pub _salt: __il::Gc<__il::Il2CppString>,
            pub _currentUserTreatmentGroup: crate::GlobalNamespace::AbTestExperimentDefinitionSO_Group,
        }
        types {
            #[cfg(feature = "AbTestExperimentDefinitionSO+Group")]
            pub Group = crate::GlobalNamespace::AbTestExperimentDefinitionSO_Group;
        }
        methods {
            inst fn AbSplit(userId: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::AbTestExperimentDefinitionSO_Group;
            inst fn ComputeCurrentUserTreatment(userId: __il::Gc<__il::Il2CppString>);
            inst fn ForceSetTreatmentGroup(group: crate::GlobalNamespace::AbTestExperimentDefinitionSO_Group);
            ctor fn New();
            inst fn OnValidate();
            inst fn _ctor() = ".ctor";
            inst fn get_currentUserTreatmentGroup() -> crate::GlobalNamespace::AbTestExperimentDefinitionSO_Group;
            inst fn get_experimentName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_test1GroupSize() -> f32;
            inst fn get_test2GroupSize() -> f32;
        }
    }
}
#[cfg(feature = "cordl_class_AbTestExperimentDefinitionSO+Group")]
cordl_type! {
    #[il2cpp("", "AbTestExperimentDefinitionSO/Group")]
    enum AbTestExperimentDefinitionSO_Group: i32 {
        Control = 0i32,
        Test1 = 1i32,
        Test2 = 2i32,
    }
}
