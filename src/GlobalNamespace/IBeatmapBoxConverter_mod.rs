use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IBeatmapBoxConverter")]
cordl_type! {
    #[il2cpp("", "IBeatmapBoxConverter", feature = "IBeatmapBoxConverter")]
    interface IBeatmapBoxConverter, contract = IBeatmapBoxConverter_Methods {
        methods {
            virtual(0) fn ConvertBoxEventGroupId(output: __il::Gc<crate::System::Collections::Generic::List_1<crate::System::ValueTuple_2<i32, i32>>>, groupId: i32, boxEventType: i32);
            virtual(1) fn ConvertRotationEvent(beat: f32, lightRotationEvent: crate::BeatmapSaveDataVersion4::LightRotationEvent, eventBox: crate::BeatmapSaveDataVersion4::LightRotationEventBox) -> __il::Gc<crate::GlobalNamespace::LightRotationBaseData>;
        }
    }
}
