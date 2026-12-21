use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsTrackerFactory")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsTrackerFactory", feature = "BeatSaber+Analytics+Settings+SettingsTrackerFactory")]
    class SettingsTrackerFactory: __il::Il2CppObject {
        methods {
            static fn CreateAudio(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::AudioSettingsTracker>;
            static fn CreateColors(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::ColorsSettingsTracker>;
            static fn CreateController(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::ControllerSettingsTracker>;
            static fn CreateEnvironments(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::EnvironmentsSettingsTracker>;
            static fn CreateGraphics(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::GraphicsSettingsTracker>;
            static fn CreateMisc(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::MiscSettingsTracker>;
            static fn CreatePlayer(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker>;
        }
    }
}
