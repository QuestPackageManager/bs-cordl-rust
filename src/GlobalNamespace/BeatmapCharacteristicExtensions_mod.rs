use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicExtensions")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicExtensions", feature = "BeatmapCharacteristicExtensions")]
    class BeatmapCharacteristicExtensions: __il::Il2CppObject {
        consts {
            kDegree360HintLocalizationKey: &'static str = "LEVEL_360DEGREE_HINT";
            kDegree360NameLocalizationKey: &'static str = "LEVEL_360DEGREE";
            kDegree360SerializedName: &'static str = "360Degree";
            kDegree90HintLocalizationKey: &'static str = "LEVEL_90DEGREE_HINT";
            kDegree90NameLocalizationKey: &'static str = "LEVEL_90DEGREE";
            kDegree90SerializedName: &'static str = "90Degree";
            kLegacyHintLocalizationKey: &'static str = "LEVEL_LEGACY_HINT";
            kLegacyNameLocalizationKey: &'static str = "LEVEL_LEGACY";
            kLegacySerializedName: &'static str = "Legacy";
            kNoArrowsHintLocalizationKey: &'static str = "LEVEL_NO_ARROWS_HINT";
            kNoArrowsNameLocalizationKey: &'static str = "LEVEL_NO_ARROWS";
            kNoArrowsSerializedName: &'static str = "NoArrows";
            kOneSaberHintLocalizationKey: &'static str = "LEVEL_ONE_SABER_HINT";
            kOneSaberNameLocalizationKey: &'static str = "LEVEL_ONE_SABER";
            kOneSaberSerializedName: &'static str = "OneSaber";
            kStandardHintLocalizationKey: &'static str = "LEVEL_STANDARD_HINT";
            kStandardNameLocalizationKey: &'static str = "LEVEL_STANDARD";
            kStandardSerializedName: &'static str = "Standard";
        }
        methods {
            static fn AsEnum(so: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) -> crate::GlobalNamespace::BeatmapCharacteristic;
            static fn BeatmapCharacteristicFromSerializedName(name: __il::Gc<__il::Il2CppString>, characteristic: __il::ByRefMut<crate::GlobalNamespace::BeatmapCharacteristic>) -> bool;
            static fn CompoundIdPartName(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString>;
            static fn ContainsRotationEvents(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> bool;
            static fn GetAllBeatmapCharacteristics() -> crate::System::ReadOnlySpan_1<crate::GlobalNamespace::BeatmapCharacteristic>;
            static fn HintLocalizationKey(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString>;
            static fn LocalizedHint(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString>;
            static fn LocalizedName(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString>;
            static fn NameLocalizationKey(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString>;
            static fn NumberOfColors(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> i32;
            static fn Requires360Movement(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> bool;
            static fn SerializedName_BeatmapCharacteristic0(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<__il::Il2CppString> = "SerializedName";
            static fn SerializedName_BeatmapCharacteristicSO1(so: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>) -> __il::Gc<__il::Il2CppString> = "SerializedName";
            static fn SortingOrder(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> i32;
        }
    }
}
