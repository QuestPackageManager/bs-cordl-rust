use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapSaveDataVersion4+BeatmapSaveData")]
cordl_type! {
    #[il2cpp("BeatmapSaveDataVersion4", "BeatmapSaveData", feature = "BeatmapSaveDataVersion4+BeatmapSaveData")]
    class BeatmapSaveData: __il::Il2CppObject {
        fields {
            pub version: __il::Gc<__il::Il2CppString>,
            pub colorNotes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>>>,
            pub bombNotes: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>>>,
            pub obstacles: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatmapBeatIndex>>>,
            pub chains: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::ChainBeatIndex>>>,
            pub arcs: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::ArcBeatIndex>>>,
            pub colorNotesData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::ColorNote>>,
            pub bombNotesData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::BombNote>>,
            pub obstaclesData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Obstacle>>,
            pub chainsData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Chain>>,
            pub arcsData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::Arc>>,
            pub njsEvents: __il::Gc<__il::Il2CppArray<__il::Gc<crate::BeatmapSaveDataVersion4::BeatIndex>>>,
            pub njsEventData: __il::Gc<__il::Il2CppArray<crate::BeatmapSaveDataVersion4::NoteJumpMovementSpeedEvent>>,
        }
        consts {
            kCurrentVersion: &'static str = "4.1.0";
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
