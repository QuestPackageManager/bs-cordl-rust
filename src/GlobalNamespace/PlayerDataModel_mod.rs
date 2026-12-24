use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PlayerDataModel")]
cordl_type! {
    #[il2cpp("", "PlayerDataModel", feature = "PlayerDataModel")]
    class PlayerDataModel: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IPlayerDataModel,
        }
        fields {
            pub autoSaveOnDisable: bool,
            pub _playerData: __il::Gc<crate::GlobalNamespace::PlayerData>,
            pub _playerDataFileModel: __il::Gc<crate::GlobalNamespace::PlayerDataFileModel>,
        }
        consts {
            kPlayerDataSaveInjectID: &'static str = "SavedPlayerData";
        }
        methods {
            inst fn FireAsyncSaveAndForget();
            inst fn Inject(playerDataJsonString: __il::Gc<__il::Il2CppString>, playerDataFileModel: __il::Gc<crate::GlobalNamespace::PlayerDataFileModel>);
            ctor fn New();
            inst fn OnApplicationPause(pauseStatus: bool);
            inst fn OnDisable();
            inst fn ResetData();
            inst fn Save();
            inst fn SaveAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn UndoUnsavedChangesAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn _ctor() = ".ctor";
            inst fn get_playerData() -> __il::Gc<crate::GlobalNamespace::PlayerData>;
            inst fn get_playerDataFileModel() -> __il::Gc<crate::GlobalNamespace::PlayerDataFileModel>;
        }
    }
}
