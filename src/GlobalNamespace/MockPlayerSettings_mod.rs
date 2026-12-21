use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_MockPlayerSettings")]
cordl_type! {
    #[il2cpp("", "MockPlayerSettings", feature = "MockPlayerSettings")]
    class MockPlayerSettings: __il::Il2CppObject {
        fields {
            pub _userName: __il::Gc<__il::Il2CppString>,
            pub _userId: __il::Gc<__il::Il2CppString>,
            pub _sortIndex: i32,
            pub _latency: i64,
            pub _autoConnect: bool,
            pub _inactiveByDefault: bool,
            pub _movementType: crate::GlobalNamespace::MockPlayerMovementType,
            pub _avatarType: crate::GlobalNamespace::MockPlayerAvatarType,
            pub _platformUserId: u64,
            pub _recodingFile: __il::Gc<__il::Il2CppString>,
            pub _aiCubeHitChance: f32,
            pub _dlcOwnership: crate::GlobalNamespace::MockPlayerDlcOwnership,
            pub _leftHanded: bool,
            pub _saberAColor: crate::UnityEngine::Color,
            pub _saberBColor: crate::UnityEngine::Color,
            pub _obstaclesColor: crate::UnityEngine::Color,
            pub _beatmapDifficulty: crate::GlobalNamespace::BeatmapDifficulty,
            pub _beatmapLevelId: __il::Gc<__il::Il2CppString>,
            pub _gameplayModifiers: __il::Gc<crate::GlobalNamespace::GameplayModifiers>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_aiCubeHitChance() -> f32;
            inst fn get_autoConnect() -> bool;
            inst fn get_avatarType() -> crate::GlobalNamespace::MockPlayerAvatarType;
            inst fn get_beatmapDifficulty() -> crate::GlobalNamespace::BeatmapDifficulty;
            inst fn get_beatmapLevelId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_dlcOwnership() -> crate::GlobalNamespace::MockPlayerDlcOwnership;
            inst fn get_gameplayModifiers() -> __il::Gc<crate::GlobalNamespace::GameplayModifiers>;
            inst fn get_inactiveByDefault() -> bool;
            inst fn get_latency() -> i64;
            inst fn get_leftHanded() -> bool;
            inst fn get_movementType() -> crate::GlobalNamespace::MockPlayerMovementType;
            inst fn get_obstaclesColor() -> crate::UnityEngine::Color;
            inst fn get_platformUserId() -> u64;
            inst fn get_recodingFile() -> __il::Gc<__il::Il2CppString>;
            inst fn get_saberAColor() -> crate::UnityEngine::Color;
            inst fn get_saberBColor() -> crate::UnityEngine::Color;
            inst fn get_sortIndex() -> i32;
            inst fn get_userId() -> __il::Gc<__il::Il2CppString>;
            inst fn get_userName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_aiCubeHitChance(value: f32);
            inst fn set_autoConnect(value: bool);
            inst fn set_avatarType(value: crate::GlobalNamespace::MockPlayerAvatarType);
            inst fn set_beatmapDifficulty(value: crate::GlobalNamespace::BeatmapDifficulty);
            inst fn set_beatmapLevelId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_dlcOwnership(value: crate::GlobalNamespace::MockPlayerDlcOwnership);
            inst fn set_gameplayModifiers(value: __il::Gc<crate::GlobalNamespace::GameplayModifiers>);
            inst fn set_inactiveByDefault(value: bool);
            inst fn set_latency(value: i64);
            inst fn set_leftHanded(value: bool);
            inst fn set_movementType(value: crate::GlobalNamespace::MockPlayerMovementType);
            inst fn set_obstaclesColor(value: crate::UnityEngine::Color);
            inst fn set_platformUserId(value: u64);
            inst fn set_recodingFile(value: __il::Gc<__il::Il2CppString>);
            inst fn set_saberAColor(value: crate::UnityEngine::Color);
            inst fn set_saberBColor(value: crate::UnityEngine::Color);
            inst fn set_sortIndex(value: i32);
            inst fn set_userId(value: __il::Gc<__il::Il2CppString>);
            inst fn set_userName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
