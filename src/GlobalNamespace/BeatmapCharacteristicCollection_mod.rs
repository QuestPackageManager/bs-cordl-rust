use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapCharacteristicCollection")]
cordl_type! {
    #[il2cpp("", "BeatmapCharacteristicCollection", feature = "BeatmapCharacteristicCollection")]
    class BeatmapCharacteristicCollection: __il::Il2CppObject {
        fields {
            pub _beatmapCharacteristicsBySerializedName: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>>>,
            pub beatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::BeatmapCharacteristic>>,
            pub disabledBeatmapCharacteristics: __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<crate::GlobalNamespace::BeatmapCharacteristic>>,
        }
        methods {
            inst fn GetBeatmapCharacteristicBySerializedName(serializedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicSO>;
            inst fn GetBeatmapCharacteristicIcon(characteristic: crate::GlobalNamespace::BeatmapCharacteristic) -> __il::Gc<crate::UnityEngine::Sprite>;
            ctor fn New(collection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollectionSO>, appStaticSettings: __il::Gc<crate::GlobalNamespace::AppStaticSettingsSO>);
            inst fn _ctor(collection: __il::Gc<crate::GlobalNamespace::BeatmapCharacteristicCollectionSO>, appStaticSettings: __il::Gc<crate::GlobalNamespace::AppStaticSettingsSO>) = ".ctor";
        }
    }
}
