use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+Destinations+SimpleBeatmapKey")]
cordl_type! {
    #[il2cpp("BeatSaber.Destinations", "SimpleBeatmapKey", feature = "BeatSaber+Destinations+SimpleBeatmapKey")]
    class SimpleBeatmapKey: __il::Il2CppObject {
        fields {
            pub characteristic: crate::BeatSaber::Destinations::BeatmapCharacteristic,
            pub difficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub levelId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New(characteristic: crate::BeatSaber::Destinations::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty, levelId: __il::Gc<__il::Il2CppString>);
            inst fn ToStruct(characteristicCollection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollection>) -> crate::GlobalNamespace::BeatmapKey;
            inst fn _ctor(characteristic: crate::BeatSaber::Destinations::BeatmapCharacteristic, difficulty: crate::GlobalNamespace::BeatmapDifficulty, levelId: __il::Gc<__il::Il2CppString>) = ".ctor";
        }
    }
}
