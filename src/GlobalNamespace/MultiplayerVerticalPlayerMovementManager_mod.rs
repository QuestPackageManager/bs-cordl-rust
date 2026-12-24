use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerVerticalPlayerMovementManager")]
cordl_type! {
    #[il2cpp("", "MultiplayerVerticalPlayerMovementManager", feature = "MultiplayerVerticalPlayerMovementManager")]
    class MultiplayerVerticalPlayerMovementManager: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _movementRange: f32,
            pub _duelMovementRange: f32,
            pub _maxMoveSpeedMetersPerSecond: f32,
            pub _accelerationMetersPerSecondSquared: f32,
            pub _decelerationMetersPerSecondSquared: f32,
            pub _minScoreDifference: f32,
            pub _multiplayerPlayersManager: __il::Gc<crate::GlobalNamespace::MultiplayerPlayersManager>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _layoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub _reusablePlayersList: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>>>,
            pub _currentSpeedsDictionary: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerFacade>, f32>>,
            pub _lastFrameBaseScore: f32,
        }
        methods {
            inst fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
