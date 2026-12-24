use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLeadPlayerProvider")]
cordl_type! {
    #[il2cpp("", "MultiplayerLeadPlayerProvider", feature = "MultiplayerLeadPlayerProvider")]
    class MultiplayerLeadPlayerProvider: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _timeToGainFirstLead: f32,
            pub _timeToLooseLead: f32,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
            pub _multiplayerController: __il::Gc<crate::GlobalNamespace::MultiplayerController>,
            pub newLeaderWasSelectedEvent: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>,
            pub _currentLeadingPlayerStartTime: f32,
            pub _currentlyDisplayedUser: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>,
            pub _currentlyLeadingUser: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>,
        }
        methods {
            inst fn HandleFirstPlayerDidChange(firstPlayer: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider_RankedPlayer>);
            inst fn HandleStateChanged(state: crate::GlobalNamespace::MultiplayerController_State);
            ctor fn New();
            inst fn OnDestroy();
            inst fn Start();
            inst fn StartProviding();
            inst fn StopProviding();
            inst fn Update();
            inst fn _ctor() = ".ctor";
            inst fn add_newLeaderWasSelectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
            inst fn remove_newLeaderWasSelectedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<__il::Il2CppString>>>);
        }
    }
}
