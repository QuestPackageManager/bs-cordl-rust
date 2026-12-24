use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionHelpSO")]
cordl_type! {
    #[il2cpp("", "MissionHelpSO", feature = "MissionHelpSO")]
    class MissionHelpSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _missionHelpId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_missionHelpId() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
