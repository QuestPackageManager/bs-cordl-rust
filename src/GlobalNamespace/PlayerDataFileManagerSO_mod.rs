use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerDataFileManagerSO")]
cordl_type! {
    #[il2cpp("", "PlayerDataFileManagerSO", feature = "PlayerDataFileManagerSO")]
    class PlayerDataFileManagerSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _buildInSongPackSerializedName: __il::Gc<__il::Il2CppString>,
            pub _allSongPackSerializedName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_allSongPackSerializedName() -> __il::Gc<__il::Il2CppString>;
            inst fn get_buildInSongPackSerializedName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
