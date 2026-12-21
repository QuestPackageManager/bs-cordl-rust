use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapBoxConverterNoConvert")]
cordl_type! {
    #[il2cpp("", "BeatmapBoxConverterNoConvert", feature = "BeatmapBoxConverterNoConvert")]
    class BeatmapBoxConverterNoConvert: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatmapBoxConverter,
        }
        methods {
            inst fn ConvertBoxEventGroupId(output: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<i32, i32>>>, groupId: i32, boxEventType: i32);
            inst fn ConvertRotationEvent(beat: f32, lightRotationEvent: crate::BeatmapSaveDataVersion4::LightRotationEvent, eventBox: crate::BeatmapSaveDataVersion4::LightRotationEventBox) -> __il::Gc<crate::GlobalNamespace::LightRotationBaseData>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
