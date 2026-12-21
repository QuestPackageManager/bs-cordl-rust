use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsAnalyticsGenerated")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsAnalyticsGenerated", feature = "BeatSaber+Analytics+Settings+SettingsAnalyticsGenerated")]
    class SettingsAnalyticsGenerated: __il::Il2CppObject {
        methods {
            static fn AppendAudioSnapshot(s: crate::BeatSaber::Settings::AudioSettings, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            static fn AppendColorsSnapshot(s: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            static fn AppendControllerSnapshot(s: crate::BeatSaber::Settings::ControllerSettings, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            static fn AppendEnvironmentsSnapshot(s: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            static fn AppendGraphicsSnapshot(s: crate::BeatSaber::Settings::QualitySettings, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            static fn AppendMiscSnapshot(s: crate::BeatSaber::Settings::MiscSettings, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
            static fn AppendPlayerSnapshot(s: __il::Gc<crate::GlobalNamespace::PlayerSpecificSettings>, results: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<__il::Gc<__il::Il2CppString>, f32>>>);
        }
    }
}
