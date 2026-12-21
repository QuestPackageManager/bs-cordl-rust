use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapLevelSaveDataVersion4+AudioSaveData")]
cordl_type! {
    #[il2cpp("BeatmapLevelSaveDataVersion4", "AudioSaveData", feature = "BeatmapLevelSaveDataVersion4+AudioSaveData")]
    class AudioSaveData: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub songChecksum: __il::Gc<__il::Il2CppString>,
            pub songSampleCount: i32,
            pub songFrequency: i32,
            pub bpmData: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapLevelSaveDataVersion4::BpmData>>>,
            pub lufsData: __il::Gc<__il::Il2CppArray<crate::BeatmapLevelSaveDataVersion4::LufsData>>,
        }
        consts {
            kCurrentVersion: &'static str = "4.0.0";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
