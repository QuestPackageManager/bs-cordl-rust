use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsChangeAnalytics")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsChangeAnalytics", feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics")]
    class SettingsChangeAnalytics: __il::Il2CppObject {
        fields {
            pub _Audio_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::AudioSettingsTracker>,
            pub _Colors_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::ColorsSettingsTracker>,
            pub _Controller_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::ControllerSettingsTracker>,
            pub _Environments_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::EnvironmentsSettingsTracker>,
            pub _Graphics_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::GraphicsSettingsTracker>,
            pub _Misc_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::MiscSettingsTracker>,
            pub _Player_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker>,
            pub _ColorsConfig_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_ColorsConfigTracker>,
            pub _EnvironmentsConfig_k__BackingField: __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_EnvironmentsConfigTracker>,
        }
        types {
            #[cfg(feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics+ColorsConfigTracker")]
            pub ColorsConfigTracker = crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_ColorsConfigTracker;
            #[cfg(feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics+EnvironmentsConfigTracker")]
            pub EnvironmentsConfigTracker = crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_EnvironmentsConfigTracker;
            #[cfg(feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics+LiveSettingsEventSender")]
            pub LiveSettingsEventSender = crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_LiveSettingsEventSender;
        }
        methods {
            ctor fn New(dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>);
            inst fn _ctor(dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>) = ".ctor";
            inst fn get_Audio() -> __il::Gc<crate::BeatSaber::Analytics::Settings::AudioSettingsTracker>;
            inst fn get_Colors() -> __il::Gc<crate::BeatSaber::Analytics::Settings::ColorsSettingsTracker>;
            inst fn get_ColorsConfig() -> __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_ColorsConfigTracker>;
            inst fn get_Controller() -> __il::Gc<crate::BeatSaber::Analytics::Settings::ControllerSettingsTracker>;
            inst fn get_Environments() -> __il::Gc<crate::BeatSaber::Analytics::Settings::EnvironmentsSettingsTracker>;
            inst fn get_EnvironmentsConfig() -> __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsChangeAnalytics_EnvironmentsConfigTracker>;
            inst fn get_Graphics() -> __il::Gc<crate::BeatSaber::Analytics::Settings::GraphicsSettingsTracker>;
            inst fn get_Misc() -> __il::Gc<crate::BeatSaber::Analytics::Settings::MiscSettingsTracker>;
            inst fn get_Player() -> __il::Gc<crate::BeatSaber::Analytics::Settings::PlayerSettingsTracker>;
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsChangeAnalytics+ColorsConfigTracker"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsChangeAnalytics/ColorsConfigTracker", feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics+ColorsConfigTracker")]
    class SettingsChangeAnalytics_ColorsConfigTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _baseline: __il::Gc<__il::Il2CppString>,
            pub _hasSnapshot: bool,
        }
        methods {
            inst fn DiffAndSend(colors: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(colors: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsChangeAnalytics+EnvironmentsConfigTracker"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsChangeAnalytics/EnvironmentsConfigTracker", feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics+EnvironmentsConfigTracker")]
    class SettingsChangeAnalytics_EnvironmentsConfigTracker: __il::Il2CppObject {
        fields {
            pub _sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>,
            pub _baseline: __il::Gc<__il::Il2CppString>,
            pub _hasSnapshot: bool,
        }
        methods {
            inst fn DiffAndSend(environments: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            ctor fn New(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>);
            inst fn TakeSnapshot(environments: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>);
            inst fn _ctor(sender: __il::Gc<crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender>) = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsChangeAnalytics+LiveSettingsEventSender"
)]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsChangeAnalytics/LiveSettingsEventSender", feature = "BeatSaber+Analytics+Settings+SettingsChangeAnalytics+LiveSettingsEventSender")]
    class SettingsChangeAnalytics_LiveSettingsEventSender: __il::Il2CppObject {
        implements {
            crate::BeatSaber::Analytics::Gameplay::EventSenders::ISettingsEventSender,
        }
        fields {
            pub _dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>,
        }
        methods {
            ctor fn New(dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>);
            inst fn SendChange(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            inst fn SendColorsOverride(configPayload: __il::Gc<__il::Il2CppString>);
            inst fn SendEnvironmentOverride(configPayload: __il::Gc<__il::Il2CppString>);
            inst fn SendSnapshot(metrics: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>) -> bool;
            inst fn _ctor(dispatcher: __il::Gc<crate::BeatSaber::Analytics::Gameplay::IGameplayEventsDispatcher>) = ".ctor";
        }
    }
}
