use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MissionObjectiveTypeCollectionInstallerSO")]
cordl_type! {
    #[il2cpp("", "MissionObjectiveTypeCollectionInstallerSO", feature = "MissionObjectiveTypeCollectionInstallerSO")]
    class MissionObjectiveTypeCollectionInstallerSO: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        fields {
            pub _missionObjectiveTypes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MissionObjectiveTypeSO>>>,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
