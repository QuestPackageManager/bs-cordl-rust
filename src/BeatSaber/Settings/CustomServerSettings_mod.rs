use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Settings+CustomServerSettings")]
cordl_type! {
    #[il2cpp("BeatSaber.Settings", "CustomServerSettings", feature = "BeatSaber+Settings+CustomServerSettings")]
    struct CustomServerSettings {
        fields {
            pub useCustomEnvironment: bool,
            pub forceGameLiftEnvironment: bool,
            pub hostName: __il::Gc<__il::Il2CppString>,
        }
    }
}
