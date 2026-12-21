use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BTSCharacterSpawnController")]
cordl_type! {
    #[il2cpp("", "BTSCharacterSpawnController", feature = "BTSCharacterSpawnController")]
    class BTSCharacterSpawnController: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _characterSpawnAnimationController: __il::Gc<crate::GlobalNamespace::BTSCharacterSpawnAnimationController>,
            pub _btsCharacterSpawnEventEffect: __il::Gc<crate::GlobalNamespace::BTSCharacterSpawnEventEffect>,
            pub _gamePause: __il::Gc<crate::GlobalNamespace::IGamePause>,
            pub _levelEndActions: __il::Gc<crate::GlobalNamespace::ILevelEndActions>,
            pub _characterSpawned: bool,
            pub _playableDirectorTimeBeforePause: f64,
            pub _animatorNormalizedTimeBeforePause: f32,
        }
        methods {
            inst fn HandleAnimationFinished();
            inst fn HandleGamePauseDidPause();
            inst fn HandleGamePauseDidResume();
            inst fn HandleGamePauseWillResume();
            inst fn HandleLevelEndActionsLevelFailed();
            inst fn HandleStartCharacterAnimation(btsCharacter: __il::Gc<crate::GlobalNamespace::BTSCharacter>);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn get_isCharacterVisible() -> bool;
            inst fn get_isSpawned() -> bool;
        }
    }
}
