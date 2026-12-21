use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayServerFiniteStateMachine")]
cordl_type! {
    #[il2cpp("", "GameplayServerFiniteStateMachine", feature = "GameplayServerFiniteStateMachine")]
    class GameplayServerFiniteStateMachine: __il::Il2CppObject {
        fields {
            pub _taskUtility_k__BackingField: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub _multiplayerSessionManager_k__BackingField: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub _ownerUserId_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _selectionMask_k__BackingField: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub _configuration_k__BackingField: crate::GlobalNamespace::GameplayServerConfiguration,
            pub _beatmapProvider_k__BackingField: __il::Gc<crate::GlobalNamespace::IServerBeatmapProvider>,
            pub _menuRpcManager_k__BackingField: __il::Gc<crate::GlobalNamespace::MenuRpcManager>,
            pub _gameplayRpcManager_k__BackingField: __il::Gc<crate::GlobalNamespace::GameplayRpcManager>,
            pub state: __il::Gc<crate::GlobalNamespace::GameState>,
            pub enteringState: bool,
        }
        types {
            #[cfg(feature = "GameplayServerFiniteStateMachine+InitParams")]
            pub InitParams = crate::GlobalNamespace::GameplayServerFiniteStateMachine_InitParams;
        }
        methods {
            ctor fn New(initParams: crate::GlobalNamespace::GameplayServerFiniteStateMachine_InitParams);
            inst fn _ctor(initParams: crate::GlobalNamespace::GameplayServerFiniteStateMachine_InitParams) = ".ctor";
            inst fn get_beatmapProvider() -> __il::Gc<crate::GlobalNamespace::IServerBeatmapProvider>;
            inst fn get_configuration() -> crate::GlobalNamespace::GameplayServerConfiguration;
            inst fn get_gameplayRpcManager() -> __il::Gc<crate::GlobalNamespace::GameplayRpcManager>;
            inst fn get_menuRpcManager() -> __il::Gc<crate::GlobalNamespace::MenuRpcManager>;
            inst fn get_multiplayerSessionManager() -> __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>;
            inst fn get_ownerUserId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_selectionMask() -> crate::GlobalNamespace::BeatmapLevelSelectionMask;
            inst fn get_taskUtility() -> __il::Gc<crate::BGNet::Core::ITaskUtility>;
            inst fn set_beatmapProvider(value: __il::Gc<crate::GlobalNamespace::IServerBeatmapProvider>);
            inst fn set_configuration(value: crate::GlobalNamespace::GameplayServerConfiguration);
            inst fn set_gameplayRpcManager(value: __il::Gc<crate::GlobalNamespace::GameplayRpcManager>);
            inst fn set_menuRpcManager(value: __il::Gc<crate::GlobalNamespace::MenuRpcManager>);
            inst fn set_multiplayerSessionManager(value: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>);
            inst fn set_ownerUserId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_selectionMask(value: crate::GlobalNamespace::BeatmapLevelSelectionMask);
            inst fn set_taskUtility(value: __il::Gc<crate::BGNet::Core::ITaskUtility>);
        }
    }
}
#[cfg(feature = "cordl_class_GameplayServerFiniteStateMachine+InitParams")]
cordl_type! {
    #[il2cpp("", "GameplayServerFiniteStateMachine/InitParams", feature = "GameplayServerFiniteStateMachine+InitParams")]
    struct GameplayServerFiniteStateMachine_InitParams {
        fields {
            pub taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>,
            pub multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>,
            pub creatorId: __il::Gc<__il::Il2CppString>,
            pub selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask,
            pub configuration: crate::GlobalNamespace::GameplayServerConfiguration,
            pub beatmapProvider: __il::Gc<crate::GlobalNamespace::IServerBeatmapProvider>,
        }
        methods {
            inst fn _ctor(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, creatorId: __il::Gc<__il::Il2CppString>, selectionMask: crate::GlobalNamespace::BeatmapLevelSelectionMask, configuration: crate::GlobalNamespace::GameplayServerConfiguration, beatmapProvider: __il::Gc<crate::GlobalNamespace::IServerBeatmapProvider>) = ".ctor";
        }
    }
}
