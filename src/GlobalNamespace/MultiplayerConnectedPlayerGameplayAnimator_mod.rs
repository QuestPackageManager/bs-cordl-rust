use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerConnectedPlayerGameplayAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerConnectedPlayerGameplayAnimator", feature = "MultiplayerConnectedPlayerGameplayAnimator")]
    class MultiplayerConnectedPlayerGameplayAnimator: crate::GlobalNamespace::MultiplayerGameplayAnimator, marker = UnityObject {
        fields {
            pub _bigAvatarAnimator: __il::Gc<crate::GlobalNamespace::MultiplayerBigAvatarAnimator>,
            pub _avatarScaleAnimator: __il::Gc<crate::GlobalNamespace::ScaleAnimator>,
            pub _defaultLightsWidth: f32,
            pub _observedLightsWidth: f32,
            pub _failController: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerLevelFailController>,
            pub _multiplayerLayoutProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLayoutProvider>,
            pub _playerSpectatingSpot: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerSpectatingSpot>,
        }
        methods {
            virtual(6) fn AnimateNewLeaderSelected(isLeading: bool);
            inst fn HandleIsObservedChanged(isObserved: bool);
            inst fn HandlePlayerDidFail();
            virtual(7) fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            virtual(5) fn OnDestroy();
            virtual(4) fn Start();
            inst fn TransitionIntoFailedState();
            inst fn _ctor() = ".ctor";
        }
    }
}
