use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapDataStats")]
cordl_type! {
    #[il2cpp("", "BeatmapDataStats", feature = "BeatmapDataStats")]
    class BeatmapDataStats: __il::Il2CppObject {
        types {
            #[cfg(feature = "BeatmapDataStats+Events")]
            pub Events = crate::GlobalNamespace::BeatmapDataStats_Events;
            #[cfg(feature = "BeatmapDataStats+Objects")]
            pub Objects = crate::GlobalNamespace::BeatmapDataStats_Objects;
        }
        methods {
            static fn CountItems_Il2CppArray0(items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>) -> crate::System::Span_1<i32> = "CountItems";
            static fn CountItems_Span_1_Span_1_1(items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>, objects: crate::System::Span_1<i32>, events: crate::System::Span_1<i32>) -> i32 = "CountItems";
            static fn GenerateReport(counts: crate::System::Span_1<i32>) -> __il::Gc<__il::Il2CppString>;
            static fn SumCounts(counts: crate::System::Span_1<i32>) -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_BeatmapDataStats+Events")]
cordl_type! {
    #[il2cpp("", "BeatmapDataStats/Events")]
    enum BeatmapDataStats_Events: i32 {
        BPM = 0i32,
        Basic = 2i32,
        Boost = 3i32,
        Color = 4i32,
        FX = 7i32,
        JumpSpeed = 1i32,
        Rotation = 5i32,
        Translation = 6i32,
    }
}
#[cfg(feature = "cordl_class_BeatmapDataStats+Objects")]
cordl_type! {
    #[il2cpp("", "BeatmapDataStats/Objects")]
    enum BeatmapDataStats_Objects: i32 {
        Notes = 0i32,
        Obstacles = 2i32,
        Sliders = 1i32,
    }
}
