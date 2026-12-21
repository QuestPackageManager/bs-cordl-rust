use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_PerceivedLoudnessPerLevelModel")]
cordl_type! {
    #[il2cpp("", "PerceivedLoudnessPerLevelModel", feature = "PerceivedLoudnessPerLevelModel")]
    class PerceivedLoudnessPerLevelModel: __il::Il2CppObject {
        fields {
            pub _loudnessLevelPerLevelId: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, f32>>,
        }
        consts {
            kDefaultLoudness: f32 = -6f32;
            kPerceivedLoudnessTarget: f32 = -11f32;
            kSfxLoudnessTarget: f32 = -10f32;
        }
        methods {
            inst fn GetLoudnessByLevelId(levelId: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn GetLoudnessByLevelIdOrNull(levelId: __il::Gc<__il::Il2CppString>) -> crate::System::Nullable_1<f32>;
            inst fn GetLoudnessCorrectionByLevelId(levelId: __il::Gc<__il::Il2CppString>) -> f32;
            inst fn GetMaxSfxVolumeByLevelId(levelId: __il::Gc<__il::Il2CppString>) -> f32;
            ctor fn New(loudnessPerLeveDataList: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO>>>);
            inst fn _ctor(loudnessPerLeveDataList: __il::Gc<crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::GlobalNamespace::PerceivedLoudnessSO>>>) = ".ctor";
        }
    }
}
