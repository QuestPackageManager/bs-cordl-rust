use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerDuelConnectedPlayerGameplayAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerDuelConnectedPlayerGameplayAnimator", feature = "MultiplayerDuelConnectedPlayerGameplayAnimator")]
    class MultiplayerDuelConnectedPlayerGameplayAnimator: crate::GlobalNamespace::MultiplayerGameplayAnimator, marker = UnityObject {
        fields {
            pub _avatarScaleAnimator: __il::Gc<crate::GlobalNamespace::ScaleAnimator>,
            pub _failController: __il::Gc<crate::GlobalNamespace::MultiplayerConnectedPlayerLevelFailController>,
        }
        methods {
            virtual(6) fn AnimateNewLeaderSelected(isLeading: bool);
            inst fn HandlePlayerDidFail();
            virtual(7) fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            virtual(5) fn OnDestroy();
            inst fn TransitionIntoFailedState();
            inst fn _ctor() = ".ctor";
        }
    }
}
