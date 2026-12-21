use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatmapBasicData")]
cordl_type! {
    #[il2cpp("", "BeatmapBasicData", feature = "BeatmapBasicData")]
    class BeatmapBasicData: __il::Il2CppObject {
        fields {
            pub noteJumpMovementSpeed: f32,
            pub noteJumpStartBeatOffset: f32,
            pub environmentName: crate::GlobalNamespace::EnvironmentName,
            pub beatmapColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>,
            pub notesCount: i32,
            pub cuttableObjectsCount: i32,
            pub obstaclesCount: i32,
            pub bombsCount: i32,
            pub mappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub lighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New(noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: f32, environmentName: crate::GlobalNamespace::EnvironmentName, beatmapColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, notesCount: i32, cuttableObjectsCount: i32, obstaclesCount: i32, bombsCount: i32, mappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn _ctor(noteJumpMovementSpeed: f32, noteJumpStartBeatOffset: f32, environmentName: crate::GlobalNamespace::EnvironmentName, beatmapColorScheme: __il::Gc<crate::GlobalNamespace::ColorScheme>, notesCount: i32, cuttableObjectsCount: i32, obstaclesCount: i32, bombsCount: i32, mappers: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, lighters: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) = ".ctor";
        }
    }
}
