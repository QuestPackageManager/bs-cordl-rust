use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_IReadonlyBeatmapLineData")]
cordl_type! {
    #[il2cpp("", "IReadonlyBeatmapLineData", feature = "IReadonlyBeatmapLineData")]
    interface IReadonlyBeatmapLineData, contract = IReadonlyBeatmapLineData_Methods {
        methods {
            virtual(0) fn get_beatmapObjectsData() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<crate::GlobalNamespace::BeatmapObjectData>>>;
        }
    }
}
