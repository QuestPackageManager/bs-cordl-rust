use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsConfigPayload")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsConfigPayload", feature = "BeatSaber+Analytics+Settings+SettingsConfigPayload")]
    class SettingsConfigPayload: __il::Il2CppObject {
        types {
            #[cfg(feature = "BeatSaber+Analytics+Settings+SettingsConfigPayload+ColorsPayload")]
            pub ColorsPayload = crate::BeatSaber::Analytics::Settings::SettingsConfigPayload_ColorsPayload;
        }
        methods {
            static fn BuildColors(colors: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>) -> __il::Gc<__il::Il2CppString>;
            static fn BuildColorsPayload(colors: __il::Gc<crate::GlobalNamespace::ColorSchemesSettings>) -> __il::Gc<crate::BeatSaber::Analytics::Settings::SettingsConfigPayload_ColorsPayload>;
            static fn BuildEnvironments(environments: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>) -> __il::Gc<__il::Il2CppString>;
            static fn BuildEnvironmentsPayload(environments: __il::Gc<crate::GlobalNamespace::OverrideEnvironmentSettings>) -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<__il::Il2CppString>>>;
            static fn Hex(color: crate::UnityEngine::Color) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Analytics+Settings+SettingsConfigPayload+ColorsPayload")]
cordl_type! {
    #[il2cpp("BeatSaber.Analytics.Settings", "SettingsConfigPayload/ColorsPayload", feature = "BeatSaber+Analytics+Settings+SettingsConfigPayload+ColorsPayload")]
    class SettingsConfigPayload_ColorsPayload: __il::Il2CppObject {
        fields {
            pub overrideType: __il::Gc<__il::Il2CppString>,
            pub schemeId: __il::Gc<__il::Il2CppString>,
            pub saberA: __il::Gc<__il::Il2CppString>,
            pub saberB: __il::Gc<__il::Il2CppString>,
            pub env0: __il::Gc<__il::Il2CppString>,
            pub env1: __il::Gc<__il::Il2CppString>,
            pub envW: __il::Gc<__il::Il2CppString>,
            pub env0Boost: __il::Gc<__il::Il2CppString>,
            pub env1Boost: __il::Gc<__il::Il2CppString>,
            pub obstacle: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
