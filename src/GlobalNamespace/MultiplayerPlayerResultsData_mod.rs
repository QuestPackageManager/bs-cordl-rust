use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerPlayerResultsData")]
cordl_type! {
    #[il2cpp("", "MultiplayerPlayerResultsData", feature = "MultiplayerPlayerResultsData")]
    class MultiplayerPlayerResultsData: __il::Il2CppObject {
        implements {
            crate::System::IComparable,
        }
        fields {
            pub connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>,
            pub multiplayerLevelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>,
            pub badge: __il::Gc<crate::GlobalNamespace::MultiplayerBadgeAwardData>,
        }
        methods {
            inst fn CompareTo(obj: __il::Gc<__il::Il2CppObject>) -> i32;
            ctor fn New(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, multiplayerLevelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            inst fn _ctor(connectedPlayer: __il::Gc<crate::GlobalNamespace::IBeatSaberConnectedPlayer>, multiplayerLevelCompletionResults: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>) = ".ctor";
        }
    }
}
