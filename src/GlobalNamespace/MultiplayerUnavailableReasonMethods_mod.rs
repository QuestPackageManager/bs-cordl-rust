use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MultiplayerUnavailableReasonMethods")]
cordl_type! {
    #[il2cpp("", "MultiplayerUnavailableReasonMethods", feature = "MultiplayerUnavailableReasonMethods")]
    class MultiplayerUnavailableReasonMethods: __il::Il2CppObject {
        consts {
            kMultiplayerUnavailableMaintenanceMode: &'static str = "MULTIPLAYER_UNAVAILABLE_MAINTENANCE_MODE";
            kMultiplayerUnavailableServerOffline: &'static str = "MULTIPLAYER_UNAVAILABLE_SERVER_OFFLINE";
            kMultiplayerUnavailableTryAgain: &'static str = "MULTIPLAYER_UNAVAILABLE_TRY_AGAIN";
            kMultiplayerUnavailableUpdateRequired: &'static str = "MULTIPLAYER_UNAVAILABLE_UPDATE_REQUIRED";
        }
        methods {
            static fn ErrorCode(multiplayerUnavailableReason: crate::GlobalNamespace::MultiplayerUnavailableReason) -> __il::Gc<__il::Il2CppString>;
            static fn GetLocalizedMessage(data: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>, language: crate::BGLib::Polyglot::LocalizationLanguage) -> __il::Gc<__il::Il2CppString>;
            static fn LocalizedKey(multiplayerUnavailableReason: crate::GlobalNamespace::MultiplayerUnavailableReason) -> __il::Gc<__il::Il2CppString>;
            static fn TryGetMultiplayerUnavailableReason(data: __il::Gc<crate::GlobalNamespace::MultiplayerStatusData>, reason: __il::ByRefMut<crate::GlobalNamespace::MultiplayerUnavailableReason>) -> bool;
            static fn VersionLessThan(currentVersion: __il::Gc<__il::Il2CppString>, minVersion: __il::Gc<__il::Il2CppString>) -> bool;
        }
    }
}
