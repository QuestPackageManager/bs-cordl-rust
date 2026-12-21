use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+Destination")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "Destination", feature = "BeatSaber+Destinations+Destination")]
    class Destination: __il::Il2CppObject {
        fields {
            pub stage: crate::BeatSaber::Destinations::DestinationTarget,
            pub levelStartParameters: __il::Gc<crate::BeatSaber::Destinations::LevelStartDestinationParameters>,
            pub arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub requiresHealthWarning: bool,
            pub loadMenu: bool,
        }
        methods {
            ctor fn New(stage: crate::BeatSaber::Destinations::DestinationTarget, levelStartDestination: __il::Gc<crate::BeatSaber::Destinations::LevelStartDestinationParameters>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, requiresHealthWarning: bool, loadMenu: bool);
            inst fn _ctor(stage: crate::BeatSaber::Destinations::DestinationTarget, levelStartDestination: __il::Gc<crate::BeatSaber::Destinations::LevelStartDestinationParameters>, arguments: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, requiresHealthWarning: bool, loadMenu: bool) = ".ctor";
        }
    }
}
