use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveTypeCollection")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveTypeCollection", feature = "MissionObjectiveTypeCollection")]
    class MissionObjectiveTypeCollection: __il::Il2CppObject {
        fields {
            pub _missionObjectiveTypeByName: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>>>,
        }
        methods {
            inst fn GetMissionObjectiveTypeByName(objectiveName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>;
            ctor fn New(missionObjectiveTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>>>);
            inst fn _ctor(missionObjectiveTypes: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>>>) = ".ctor";
        }
    }
}
