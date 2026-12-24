use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLocalActivePlayerGameplayAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerLocalActivePlayerGameplayAnimator", feature = "MultiplayerLocalActivePlayerGameplayAnimator")]
    class MultiplayerLocalActivePlayerGameplayAnimator: crate::GlobalNamespace::MultiplayerGameplayAnimator, marker = UnityObject {
        fields {
            pub _coreGameHUDController: __il::Gc<crate::GlobalNamespace::CoreGameHUDController>,
            pub _multiplayerPositionHUDController: __il::Gc<crate::GlobalNamespace::MultiplayerPositionHUDController>,
            pub _levelEndActionsPublisher: __il::Gc<crate::GlobalNamespace::IMultiplayerLevelEndActionsPublisher>,
            pub _fadeOutHUDTween: __il::Gc<crate::Tweening::FloatTween>,
            pub _initialized: bool,
        }
        methods {
            virtual(6) fn AnimateNewLeaderSelected(isLeading: bool);
            inst fn HandlePlayerDidFinish(levelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            virtual(7) fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            inst fn InitializeIfNeeded();
            ctor fn New();
            virtual(5) fn OnDestroy();
            inst fn TransitionIntoFailedState();
            inst fn _InitializeIfNeeded_b__6_0(f: f32) = "<InitializeIfNeeded>b__6_0";
            inst fn _ctor() = ".ctor";
        }
    }
}
