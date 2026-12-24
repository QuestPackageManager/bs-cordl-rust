use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IMultiplayerLevelEndActionsListener")]
cordl_type! {
    #[il2cpp("", "IMultiplayerLevelEndActionsListener", feature = "IMultiplayerLevelEndActionsListener")]
    interface IMultiplayerLevelEndActionsListener, contract = IMultiplayerLevelEndActionsListener_Methods {
        methods {
            virtual(0) fn ReportPlayerDidFinish(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
            virtual(1) fn ReportPlayerNetworkDidFailed(results: __il::Gc<crate::GlobalNamespace::MultiplayerLevelCompletionResults>);
        }
    }
}
