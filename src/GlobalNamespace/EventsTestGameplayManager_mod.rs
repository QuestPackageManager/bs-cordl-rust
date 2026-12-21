use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_EventsTestGameplayManager")]
cordl_type! {
    #[il2cpp("", "EventsTestGameplayManager", feature = "EventsTestGameplayManager")]
    class EventsTestGameplayManager: crate::UnityEngine::MonoBehaviour {
        fields {
            pub _moveTime: bool,
            pub _spawnTestBox: bool,
            pub _beatmapCallbacksController: __il::Gc<crate::GlobalNamespace::BeatmapCallbacksController>,
            pub _beatmapData: __il::Gc<crate::GlobalNamespace::BeatmapData>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub _basicBeatmapEventType: crate::GlobalNamespace::BasicBeatmapEventType,
            pub _floatValue: f32,
            pub _beatmapEventDataBoxGroupLists: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapEventDataBoxGroupList>>>,
            pub groupState: __il::Gc<__il::Il2CppArray<bool>>,
            pub _beatmapEventTypeBindings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::KeyCode, crate::GlobalNamespace::BasicBeatmapEventType>>,
            pub _intBindings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::KeyCode, i32>>,
            pub _beatmapValuesBindings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::KeyCode, i32>>,
            pub _floatValuesBindings: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::UnityEngine::KeyCode, f32>>,
            pub _rotatingLasers: bool,
        }
        consts {
            kNumberOfLightGroups: i32 = 20i32;
        }
        types {
            #[cfg(feature = "EventsTestGameplayManager+MockBeatToTimeConverter")]
            pub MockBeatToTimeConverter = crate::GlobalNamespace::EventsTestGameplayManager_MockBeatToTimeConverter;
        }
        methods {
            inst fn AddEventsForLightGroup(lightGroupId: i32);
            inst fn AddInstantToggleEventsForLightGroup(lightGroupId: i32);
            inst fn AddTestBox();
            inst fn AddToggleEventsForLightGroup(lightGroupId: i32, color: crate::GlobalNamespace::EnvironmentColorType);
            ctor fn New();
            inst fn Start();
            inst fn Update();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_EventsTestGameplayManager+MockBeatToTimeConverter")]
cordl_type! {
    #[il2cpp("", "EventsTestGameplayManager/MockBeatToTimeConverter", feature = "EventsTestGameplayManager+MockBeatToTimeConverter")]
    class EventsTestGameplayManager_MockBeatToTimeConverter: __il::Il2CppObject {
        implements {
            crate::GlobalNamespace::IBeatToTimeConverter,
        }
        fields {
            pub _bpm: f32,
        }
        methods {
            inst fn ConvertBeatToTime(beat: f32) -> f32;
            ctor fn New(bpm: f32);
            inst fn _ctor(bpm: f32) = ".ctor";
        }
    }
}
