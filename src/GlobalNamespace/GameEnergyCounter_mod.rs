use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameEnergyCounter")]
cordl_type! {
    #[il2cpp("", "GameEnergyCounter", feature = "GameEnergyCounter")]
    class GameEnergyCounter: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        implements {
            crate::GlobalNamespace::IGameEnergyCounter,
        }
        fields {
            pub _batteryLives: i32,
            pub _initData: __il::Gc<crate::GlobalNamespace::GameEnergyCounter_InitData>,
            pub _beatmapObjectManager: __il::Gc<crate::GlobalNamespace::BeatmapObjectManager>,
            pub _playerHeadAndObstacleInteraction: __il::Gc<crate::GlobalNamespace::PlayerHeadAndObstacleInteraction>,
            pub _timeHelper: __il::Gc<crate::GlobalNamespace::TimeHelper>,
            pub _saberClashChecker: __il::Gc<crate::GlobalNamespace::SaberClashChecker>,
            pub _blockLevelGameplayAnalyticsEventsCache: __il::Gc<crate::GlobalNamespace::IBlockLevelGameplayAnalyticsEventsCache>,
            pub _audioTimeSource: __il::Gc<crate::GlobalNamespace::IAudioTimeSource>,
            pub didInitEvent: __il::Gc<crate::System::Action>,
            pub gameEnergyDidReach0Event: __il::Gc<crate::System::Action>,
            pub gameEnergyDidChangeEvent: __il::Gc<crate::System::Action_1<f32>>,
            pub _energy_k__BackingField: f32,
            pub _energyType_k__BackingField: crate::GlobalNamespace::GameplayModifiers_EnergyType,
            pub _instaFail_k__BackingField: bool,
            pub _noFail_k__BackingField: bool,
            pub _failOnSaberClash_k__BackingField: bool,
            pub _isInitialized: bool,
            pub _didReach0Energy: bool,
            pub _nextFrameEnergyChange: f32,
            pub _obstacleEnterTimes: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::GlobalNamespace::ObstacleController>, f32>>,
        }
        consts {
            kBadBurstSliderElementEnergyDrain: f32 = 0.025f32;
            kBadNoteEnergyDrain: f32 = 0.1f32;
            kGoodBurstSliderElementCharge: f32 = 0.002f32;
            kGoodNoteEnergyCharge: f32 = 0.01f32;
            kHitBombEnergyDrain: f32 = 0.15f32;
            kMissBurstSliderElementEnergyDrain: f32 = 0.03f32;
            kMissNoteEnergyDrain: f32 = 0.15f32;
            kObstacleEnergyDrainPerSecond: f32 = 1.3f32;
        }
        types {
            #[cfg(feature = "GameEnergyCounter+InitData")]
            pub InitData = crate::GlobalNamespace::GameEnergyCounter_InitData;
        }
        methods {
            inst fn HandleNoteWasCut(noteController: __il::Gc<crate::GlobalNamespace::NoteController>, noteCutInfo: __il::ByRef<crate::GlobalNamespace::NoteCutInfo>);
            inst fn HandleNoteWasMissed(noteController: __il::Gc<crate::GlobalNamespace::NoteController>);
            inst fn HandlePlayerHeadDidEnterObstacle(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn HandlePlayerHeadDidLeaveObstacle(obstacleController: __il::Gc<crate::GlobalNamespace::ObstacleController>);
            inst fn LateUpdate();
            ctor fn New();
            inst fn OnDestroy();
            inst fn ProcessEnergyChange(energyChange: f32);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didInitEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_gameEnergyDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn add_gameEnergyDidReach0Event(value: __il::Gc<crate::System::Action>);
            inst fn get_batteryEnergy() -> i32;
            inst fn get_batteryLives() -> i32;
            inst fn get_energy() -> f32;
            inst fn get_energyType() -> crate::GlobalNamespace::GameplayModifiers_EnergyType;
            inst fn get_failOnSaberClash() -> bool;
            inst fn get_instaFail() -> bool;
            inst fn get_isInitialized() -> bool;
            inst fn get_noFail() -> bool;
            inst fn remove_didInitEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_gameEnergyDidChangeEvent(value: __il::Gc<crate::System::Action_1<f32>>);
            inst fn remove_gameEnergyDidReach0Event(value: __il::Gc<crate::System::Action>);
            inst fn set_energy(value: f32);
            inst fn set_energyType(value: crate::GlobalNamespace::GameplayModifiers_EnergyType);
            inst fn set_failOnSaberClash(value: bool);
            inst fn set_instaFail(value: bool);
            inst fn set_noFail(value: bool);
        }
    }
}
#[cfg(feature = "cordl_class_GameEnergyCounter+InitData")]
cordl_type! {
    #[il2cpp("", "GameEnergyCounter/InitData", feature = "GameEnergyCounter+InitData")]
    class GameEnergyCounter_InitData: __il::Il2CppObject {
        fields {
            pub energyType: crate::GlobalNamespace::GameplayModifiers_EnergyType,
            pub noFail: bool,
            pub instaFail: bool,
            pub failOnSaberClash: bool,
        }
        methods {
            ctor fn New(energyType: crate::GlobalNamespace::GameplayModifiers_EnergyType, noFail: bool, instaFail: bool, failOnSaberClash: bool);
            inst fn _ctor(energyType: crate::GlobalNamespace::GameplayModifiers_EnergyType, noFail: bool, instaFail: bool, failOnSaberClash: bool) = ".ctor";
        }
    }
}
