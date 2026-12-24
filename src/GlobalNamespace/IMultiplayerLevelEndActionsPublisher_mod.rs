use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerLevelEndActionsPublisher")]
cordl_type! {
    #[il2cpp("", "IMultiplayerLevelEndActionsPublisher", feature = "IMultiplayerLevelEndActionsPublisher")]
    interface IMultiplayerLevelEndActionsPublisher, contract = IMultiplayerLevelEndActionsPublisher_Methods {
        methods {
            virtual(0) fn add_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            virtual(2) fn add_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            virtual(1) fn remove_playerDidFinishEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
            virtual(3) fn remove_playerNetworkDidFailedEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>>>);
        }
    }
}
