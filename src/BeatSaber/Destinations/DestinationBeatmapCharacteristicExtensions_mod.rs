use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+DestinationBeatmapCharacteristicExtensions")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "DestinationBeatmapCharacteristicExtensions", feature = "BeatSaber+Destinations+DestinationBeatmapCharacteristicExtensions")]
    class DestinationBeatmapCharacteristicExtensions: __il::Il2CppObject {
        methods {
            static fn FromSerializedName(serializedName: __il::Gc<__il::Il2CppString>) -> crate::BeatSaber::Destinations::BeatmapCharacteristic;
            static fn ToSerializedName(characteristic: crate::BeatSaber::Destinations::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString>;
        }
    }
}
