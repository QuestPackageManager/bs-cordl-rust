use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+EventBox")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "EventBox", feature = "BeatmapSaveDataVersion4+EventBox")]
    struct EventBox {
        fields {
            pub f: i32,
            pub e: i32,
            pub l: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>>>,
        }
    }
}
