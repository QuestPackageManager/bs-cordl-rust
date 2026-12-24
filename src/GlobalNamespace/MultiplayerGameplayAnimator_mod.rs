use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerGameplayAnimator")]
cordl_type! {
    #[il2cpp("", "MultiplayerGameplayAnimator", feature = "MultiplayerGameplayAnimator")]
    class MultiplayerGameplayAnimator: crate::UnityEngine::MonoBehaviour, contract = MultiplayerGameplayAnimator_Methods, marker = UnityObject {
        fields {
            pub _activeLightsColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _leadingLightsColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _failedLightsColor: __il::Gc<crate::GlobalNamespace::ColorSO>,
            pub _leadingSwitchCrossFadeDuration: f32,
            pub _gameplayLightsAnimators: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightsAnimator>>>,
            pub _allLightsAnimators: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::LightsAnimator>>>,
            pub _leadPlayerProvider: __il::Gc<crate::GlobalNamespace::MultiplayerLeadPlayerProvider>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub tweeningManager: __il::Gc<crate::Tweening::TimeTweeningManager>,
            pub connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
        }
        methods {
            abstract(6) fn AnimateNewLeaderSelected(isLeading: bool);
            inst fn HandleNewLeaderWasSelected(userId: __il::Gc<__il::Il2CppString>);
            virtual(7) fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            virtual(5) fn OnDestroy();
            virtual(4) fn Start();
            inst fn _ctor() = ".ctor";
        }
    }
}
