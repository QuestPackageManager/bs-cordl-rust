use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+GameplayEnvironmentOverride")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "GameplayEnvironmentOverride", feature = "BeatSaber+Destinations+GameplayEnvironmentOverride")]
    class GameplayEnvironmentOverride: __il::Il2CppObject {
        fields {
            pub environment: __il::Gc<__il::Il2CppString>,
            pub colorScheme: __il::Gc<__il::Il2CppString>,
            pub overrideLightshowColors: bool,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppString_Il2CppString__cordl_bool1(environment: __il::Gc<__il::Il2CppString>, colorScheme: __il::Gc<__il::Il2CppString>, overrideLightshowColors: bool);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppString_Il2CppString__cordl_bool1(environment: __il::Gc<__il::Il2CppString>, colorScheme: __il::Gc<__il::Il2CppString>, overrideLightshowColors: bool) = ".ctor";
            inst fn get_overrideColorScheme() -> bool;
            inst fn get_overrideEnvironment() -> bool;
        }
    }
}
