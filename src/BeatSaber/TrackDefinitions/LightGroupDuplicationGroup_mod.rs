use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+TrackDefinitions+LightGroupDuplicationGroup")]
cordl_type! {
    #[il2cpp("BeatSaber.TrackDefinitions", "LightGroupDuplicationGroup", feature = "BeatSaber+TrackDefinitions+LightGroupDuplicationGroup")]
    class LightGroupDuplicationGroup: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _duplicationGroupName: __il::Gc<__il::Il2CppString>,
            pub _lightGroups: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_duplicationGroupName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_lightGroups() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightGroupSO>>>;
        }
    }
}
