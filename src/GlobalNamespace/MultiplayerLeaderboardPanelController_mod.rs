use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerLeaderboardPanelController")]
cordl_type! {
    #[il2cpp("", "MultiplayerLeaderboardPanelController", feature = "MultiplayerLeaderboardPanelController")]
    class MultiplayerLeaderboardPanelController: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::MultiplayerLeaderboardPanelItem>>>,
            pub _scoreProvider: __il::Gc<crate::GlobalNamespace::MultiplayerScoreProvider>,
        }
        methods {
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
