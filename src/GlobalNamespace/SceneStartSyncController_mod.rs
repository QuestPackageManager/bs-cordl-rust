use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SceneStartSyncController")]
cordl_type! {
    #[il2cpp("", "SceneStartSyncController", feature = "SceneStartSyncController")]
    class SceneStartSyncController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>,
            pub syncStartDidSuccessEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub syncStartDidReceiveTooLateEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub syncStartDidFailEvent: __il::Gc<crate::System::Action>,
            pub _sceneStartHandler: __il::Gc<crate::GlobalNamespace::SceneStartHandler>,
            pub _playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>,
            pub _waitStartTime: f32,
            pub _sceneSyncStarted: bool,
        }
        consts {
            kLoadOtherTimeout: f32 = 15f32;
            kLoadSelfTimeout: f32 = 20f32;
        }
        methods {
            inst fn HandleSceneSetupDidFinish(sessionGameId: __il::Gc<__il::Il2CppString>);
            inst fn HandleSceneSetupDidReceiveTooLate(sessionGameId: __il::Gc<__il::Il2CppString>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartSceneLoadSync(playersAtGameStartModel: __il::Gc<crate::GlobalNamespace::PlayersSpecificSettingsAtGameStartModel>);
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_syncStartDidFailEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_syncStartDidReceiveTooLateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn add_syncStartDidSuccessEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_syncStartDidFailEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_syncStartDidReceiveTooLateEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_syncStartDidSuccessEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
