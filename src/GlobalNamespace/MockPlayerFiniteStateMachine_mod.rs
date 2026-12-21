use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerFiniteStateMachine")]
cordl_type! {
    #[il2cpp("", "MockPlayerFiniteStateMachine", feature = "MockPlayerFiniteStateMachine")]
    class MockPlayerFiniteStateMachine: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        methods {
            inst fn Dispose();
            ctor fn New(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, menuRpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>, beatmapDataProvider: __il::Gc<crate::GlobalNamespace::IMockBeatmapDataProvider>, lobbyPoseGenerator: __il::Gc<crate::GlobalNamespace::MockPlayerLobbyPoseGenerator>, gamePoseGenerator: __il::Gc<crate::GlobalNamespace::MockPlayerGamePoseGenerator>, entitlementResolver: __il::Gc<crate::GlobalNamespace::IMockPlayerEntitlementResolver>);
            inst fn RecommendBeatmap(beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty, beatmapLevelId: __il::Gc<__il::Il2CppString>);
            inst fn RecommendGameplayModifiers(gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn ResendLevelEntitlement();
            inst fn SetIsReady(isReady: bool);
            inst fn Tick();
            inst fn _ctor(taskUtility: __il::Gc<crate::BGNet::Core::ITaskUtility>, multiplayerSessionManager: __il::Gc<crate::GlobalNamespace::IBeatSaberMultiplayerSessionManager>, gameplayRpcManager: __il::Gc<crate::GlobalNamespace::IGameplayRpcManager>, menuRpcManager: __il::Gc<crate::GlobalNamespace::IMenuRpcManager>, beatmapDataProvider: __il::Gc<crate::GlobalNamespace::IMockBeatmapDataProvider>, lobbyPoseGenerator: __il::Gc<crate::GlobalNamespace::MockPlayerLobbyPoseGenerator>, gamePoseGenerator: __il::Gc<crate::GlobalNamespace::MockPlayerGamePoseGenerator>, entitlementResolver: __il::Gc<crate::GlobalNamespace::IMockPlayerEntitlementResolver>) = ".ctor";
            inst fn get_gamePoseGenerator() -> __il::Gc<crate::GlobalNamespace::MockPlayerGamePoseGenerator>;
            inst fn get_inactiveByDefault() -> bool;
            inst fn get_leftHanded() -> bool;
            inst fn get_obstaclesColor() -> crate::UnityEngine::Color;
            inst fn get_saberAColor() -> crate::UnityEngine::Color;
            inst fn get_saberBColor() -> crate::UnityEngine::Color;
            inst fn set_inactiveByDefault(value: bool);
            inst fn set_leftHanded(value: bool);
            inst fn set_obstaclesColor(value: crate::UnityEngine::Color);
            inst fn set_saberAColor(value: crate::UnityEngine::Color);
            inst fn set_saberBColor(value: crate::UnityEngine::Color);
        }
    }
}
