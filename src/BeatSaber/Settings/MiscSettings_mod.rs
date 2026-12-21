use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+MiscSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "MiscSettings", feature = "BeatSaber+Settings+MiscSettings")]
    struct MiscSettings {
        fields {
            pub region: i32,
            pub language: __il::Gc<__il::Il2CppString>,
            pub pauseButtonResponse: crate::BeatSaber::Settings::MiscSettings_ResponseLevel,
        }
        types {
            #[cfg(feature = "BeatSaber+Settings+MiscSettings+ResponseLevel")]
            pub ResponseLevel = crate::BeatSaber::Settings::MiscSettings_ResponseLevel;
        }
    }
}
#[cfg(feature = "cordl_class_BeatSaber+Settings+MiscSettings+ResponseLevel")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "MiscSettings/ResponseLevel")]
    enum MiscSettings_ResponseLevel: i32 {
        Instant = 0i32,
        Long = 1i32,
    }
}
