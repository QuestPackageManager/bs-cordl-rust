use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_GameplayModifiers")]
cordl_type! {
    #[il2cpp("", "GameplayModifiers", feature = "GameplayModifiers")]
    class GameplayModifiers: __il::Il2CppObject {
        implements {
            crate::LiteNetLib::Utils::INetImmutableSerializable,
            crate::LiteNetLib::Utils::INetImmutableSerializable_1<__il::Gc<crate::GlobalNamespace::GameplayModifiers>>,
        }
        fields {
            pub _energyType: crate::GlobalNamespace::GameplayModifiers_EnergyType,
            pub _noFailOn0Energy: bool,
            pub _instaFail: bool,
            pub _failOnSaberClash: bool,
            pub _enabledObstacleType: crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType,
            pub _fastNotes: bool,
            pub _strictAngles: bool,
            pub _disappearingArrows: bool,
            pub _ghostNotes: bool,
            pub _noBombs: bool,
            pub _songSpeed: crate::GlobalNamespace::GameplayModifiers_SongSpeed,
            pub _noArrows: bool,
            pub _proMode: bool,
            pub _zenMode: bool,
            pub _smallCubes: bool,
        }
        types {
            #[cfg(feature = "GameplayModifiers+EnabledObstacleType")]
            pub EnabledObstacleType = crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType;
            #[cfg(feature = "GameplayModifiers+EnergyType")]
            pub EnergyType = crate::GlobalNamespace::GameplayModifiers_EnergyType;
            #[cfg(feature = "GameplayModifiers+SongSpeed")]
            pub SongSpeed = crate::GlobalNamespace::GameplayModifiers_SongSpeed;
        }
        methods {
            inst fn AreBeatmapTransformValuesEqual(other: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> bool;
            inst fn AreValuesEqual(other: __il::Gc<crate::GlobalNamespace::GameplayModifiers>) -> bool;
            inst fn CopyWith(energyType: crate::System::Nullable_1<crate::GlobalNamespace::GameplayModifiers_EnergyType>, noFailOn0Energy: crate::System::Nullable_1<bool>, instaFail: crate::System::Nullable_1<bool>, failOnSaberClash: crate::System::Nullable_1<bool>, enabledObstacleType: crate::System::Nullable_1<crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType>, noBombs: crate::System::Nullable_1<bool>, fastNotes: crate::System::Nullable_1<bool>, strictAngles: crate::System::Nullable_1<bool>, disappearingArrows: crate::System::Nullable_1<bool>, songSpeed: crate::System::Nullable_1<crate::GlobalNamespace::GameplayModifiers_SongSpeed>, noArrows: crate::System::Nullable_1<bool>, ghostNotes: crate::System::Nullable_1<bool>, proMode: crate::System::Nullable_1<bool>, zenMode: crate::System::Nullable_1<bool>, smallCubes: crate::System::Nullable_1<bool>) -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            static fn CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            static fn FromGameplayModifierMask(mask: crate::GlobalNamespace::GameplayModifierMask) -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn GetBeatmapTransformHashCode() -> i32;
            inst fn IsWithoutModifiers() -> bool;
            inst fn LiteNetLib_Utils_INetImmutableSerializable_GameplayModifiers__CreateFromSerializedData(reader: __il::Gc<crate::LiteNetLib::Utils::NetDataReader>) -> __il::Gc<crate::GlobalNamespace::GameplayModifiers> = "LiteNetLib.Utils.INetImmutableSerializable<GameplayModifiers>.CreateFromSerializedData";
            ctor fn New_0();
            ctor fn New_GameplayModifiers_EnergyType__cordl_bool__cordl_bool__cordl_bool_GameplayModifiers_EnabledObstacleType__cordl_bool__cordl_bool__cordl_bool__cordl_bool_GameplayModifiers_SongSpeed__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool1(energyType: crate::GlobalNamespace::GameplayModifiers_EnergyType, noFailOn0Energy: bool, instaFail: bool, failOnSaberClash: bool, enabledObstacleType: crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType, noBombs: bool, fastNotes: bool, strictAngles: bool, disappearingArrows: bool, songSpeed: crate::GlobalNamespace::GameplayModifiers_SongSpeed, noArrows: bool, ghostNotes: bool, proMode: bool, zenMode: bool, smallCubes: bool);
            inst fn Serialize(writer: __il::Gc<crate::LiteNetLib::Utils::NetDataWriter>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_GameplayModifiers_EnergyType__cordl_bool__cordl_bool__cordl_bool_GameplayModifiers_EnabledObstacleType__cordl_bool__cordl_bool__cordl_bool__cordl_bool_GameplayModifiers_SongSpeed__cordl_bool__cordl_bool__cordl_bool__cordl_bool__cordl_bool1(energyType: crate::GlobalNamespace::GameplayModifiers_EnergyType, noFailOn0Energy: bool, instaFail: bool, failOnSaberClash: bool, enabledObstacleType: crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType, noBombs: bool, fastNotes: bool, strictAngles: bool, disappearingArrows: bool, songSpeed: crate::GlobalNamespace::GameplayModifiers_SongSpeed, noArrows: bool, ghostNotes: bool, proMode: bool, zenMode: bool, smallCubes: bool) = ".ctor";
            inst fn get_BeatmapTransformValues() -> crate::System::ValueTuple_4<bool, crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType, bool, bool>;
            inst fn get_cutAngleTolerance() -> f32;
            inst fn get_disappearingArrows() -> bool;
            inst fn get_enabledObstacleType() -> crate::GlobalNamespace::GameplayModifiers_EnabledObstacleType;
            inst fn get_energyType() -> crate::GlobalNamespace::GameplayModifiers_EnergyType;
            inst fn get_failOnSaberClash() -> bool;
            inst fn get_fastNotes() -> bool;
            inst fn get_ghostNotes() -> bool;
            inst fn get_instaFail() -> bool;
            inst fn get_noArrows() -> bool;
            inst fn get_noBombs() -> bool;
            inst fn get_noFailOn0Energy() -> bool;
            inst fn get_notesUniformScale() -> f32;
            inst fn get_proMode() -> bool;
            inst fn get_smallCubes() -> bool;
            inst fn get_songSpeed() -> crate::GlobalNamespace::GameplayModifiers_SongSpeed;
            inst fn get_songSpeedMul() -> f32;
            inst fn get_strictAngles() -> bool;
            inst fn get_zenMode() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_GameplayModifiers+EnabledObstacleType")]
cordl_type! {
    #[il2cpp("", "GameplayModifiers/EnabledObstacleType")]
    enum GameplayModifiers_EnabledObstacleType: i32 {
        All = 0i32,
        FullHeightOnly = 1i32,
        NoObstacles = 2i32,
    }
}
#[cfg(feature = "cordl_class_GameplayModifiers+EnergyType")]
cordl_type! {
    #[il2cpp("", "GameplayModifiers/EnergyType")]
    enum GameplayModifiers_EnergyType: i32 {
        Bar = 0i32,
        Battery = 1i32,
    }
}
#[cfg(feature = "cordl_class_GameplayModifiers+SongSpeed")]
cordl_type! {
    #[il2cpp("", "GameplayModifiers/SongSpeed")]
    enum GameplayModifiers_SongSpeed: i32 {
        Faster = 1i32,
        Normal = 0i32,
        Slower = 2i32,
        SuperFast = 3i32,
    }
}
