use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache")]
cordl_type! {
    #[il2cpp("", "BlockLevelGameplayAnalyticsEventsCache", feature = "BlockLevelGameplayAnalyticsEventsCache")]
    class BlockLevelGameplayAnalyticsEventsCache: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache,
        }
        fields {
            pub _goodCuts: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData>>,
            pub _badCuts: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData>>,
            pub _missedBlocks: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData>>,
            pub _bombHits: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData>>,
            pub _obstacleHits: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData>>,
        }
        consts {
            kDefaultBlocksCacheCapacity: i32 = 512i32;
            kDefaultBombsCacheCapacity: i32 = 20i32;
            kDefaultObstaclesCacheCapacity: i32 = 50i32;
        }
        types {
            #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
            pub BadHitBlockData = crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData;
            #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
            pub BombHitData = crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData;
            #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
            pub GoodHitBlockData = crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData;
            #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
            pub MissedBlockData = crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData;
            #[cfg(feature = "BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
            pub ObstacleHitData = crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData;
        }
        methods {
            inst fn AddBadCut(beat: f32, failReason: crate::GlobalNamespace::NoteCutInfo_FailReason, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            inst fn AddBlockMiss(beat: f32, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            inst fn AddBombCut(beat: f32);
            inst fn AddGoodCut(beat: f32, score: f32, colorType: crate::GlobalNamespace::ColorType, gameplayType: crate::GlobalNamespace::NoteData_GameplayType, lineIndex: crate::System::Nullable_1<i32>, lineLayer: crate::System::Nullable_1<crate::GlobalNamespace::NoteLineLayer>);
            inst fn AddObstacleHit(beat: f32, duration: f32);
            inst fn IsEmpty() -> bool;
            ctor fn New(maxBlocks: i32, maxBombs: i32, maxObstacles: i32);
            inst fn SerializeJSON() -> __il::Gc<__il::Il2CppString>;
            inst fn WriteBadHitBlocksArray(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>, blocks: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData>>);
            inst fn WriteBombsHitArray(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>, bombHits: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_BombHitData>>);
            static fn WriteCommonBlockFieldsToJson(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>, beat: f32, colorType: u8, gameplayType: u8, lineIndex: crate::System::Nullable_1<u8>, lineLayer: crate::System::Nullable_1<u8>);
            static fn WriteGoodCutsArray(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>, blocks: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData>>);
            inst fn WriteMissedBlocksArray(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>, missedBlocks: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_MissedBlockData>>);
            inst fn WriteObstaclesHitArray(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonTextWriter>, obstacleHits: __il::Gc<crate::System::Collections::Generic::List_1<crate::GlobalNamespace::BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData>>);
            inst fn _ctor(maxBlocks: i32, maxBombs: i32, maxObstacles: i32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
cordl_type! {
    #[il2cpp("", "BlockLevelGameplayAnalyticsEventsCache/BadHitBlockData", feature = "BlockLevelGameplayAnalyticsEventsCache+BadHitBlockData")]
    struct BlockLevelGameplayAnalyticsEventsCache_BadHitBlockData {
        fields {
            pub Beat: f32,
            pub FailReason: u8,
            pub ColorType: u8,
            pub GameplayType: u8,
            pub LineIndex: crate::System::Nullable_1<u8>,
            pub LineLayer: crate::System::Nullable_1<u8>,
        }
        methods {
            inst fn WriteFieldsToJson(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            inst fn _ctor(beat: f32, failReason: u8, colorType: u8, gameplayType: u8, lineIndex: crate::System::Nullable_1<u8>, lineLayer: crate::System::Nullable_1<u8>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
cordl_type! {
    #[il2cpp("", "BlockLevelGameplayAnalyticsEventsCache/BombHitData", feature = "BlockLevelGameplayAnalyticsEventsCache+BombHitData")]
    struct BlockLevelGameplayAnalyticsEventsCache_BombHitData {
        fields {
            pub Beat: f32,
        }
        methods {
            inst fn WriteFieldsToJson(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            inst fn _ctor(beat: f32) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
cordl_type! {
    #[il2cpp("", "BlockLevelGameplayAnalyticsEventsCache/GoodHitBlockData", feature = "BlockLevelGameplayAnalyticsEventsCache+GoodHitBlockData")]
    struct BlockLevelGameplayAnalyticsEventsCache_GoodHitBlockData {
        fields {
            pub Beat: f32,
            pub Score: f32,
            pub ColorType: u8,
            pub GameplayType: u8,
            pub LineIndex: crate::System::Nullable_1<u8>,
            pub LineLayer: crate::System::Nullable_1<u8>,
        }
        methods {
            inst fn WriteFieldsToJson(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            inst fn _ctor(beat: f32, score: f32, colorType: u8, gameplayType: u8, lineIndex: crate::System::Nullable_1<u8>, lineLayer: crate::System::Nullable_1<u8>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
cordl_type! {
    #[il2cpp("", "BlockLevelGameplayAnalyticsEventsCache/MissedBlockData", feature = "BlockLevelGameplayAnalyticsEventsCache+MissedBlockData")]
    struct BlockLevelGameplayAnalyticsEventsCache_MissedBlockData {
        fields {
            pub Beat: f32,
            pub ColorType: u8,
            pub GameplayType: u8,
            pub LineIndex: crate::System::Nullable_1<u8>,
            pub LineLayer: crate::System::Nullable_1<u8>,
        }
        methods {
            inst fn WriteFieldsToJson(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            inst fn _ctor(beat: f32, colorType: u8, gameplayType: u8, lineIndex: crate::System::Nullable_1<u8>, lineLayer: crate::System::Nullable_1<u8>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
cordl_type! {
    #[il2cpp("", "BlockLevelGameplayAnalyticsEventsCache/ObstacleHitData", feature = "BlockLevelGameplayAnalyticsEventsCache+ObstacleHitData")]
    struct BlockLevelGameplayAnalyticsEventsCache_ObstacleHitData {
        fields {
            pub Beat: f32,
            pub Duration: f32,
        }
        methods {
            inst fn WriteFieldsToJson(jsonWriter: __il::Gc<crate::Newtonsoft::Json::JsonWriter>);
            inst fn _ctor(beat: f32, duration: f32) = ".ctor";
        }
    }
}
