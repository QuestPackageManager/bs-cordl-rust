use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_AutoRecord")]
cordl_type! {
    #[il2cpp("", "AutoRecord", feature = "AutoRecord")]
    class AutoRecord: __il::Il2CppObject {
        types {
            #[cfg(feature = "AutoRecord+Beatmap")]
            pub Beatmap = crate::GlobalNamespace::AutoRecord_Beatmap;
        }
        methods {
            static fn AddNoteHandFrames(note: __il::Gc<crate::GlobalNamespace::NoteData>, noteLineCount: i32, cutStart: f32, cutEnd: f32, trackOrientation: crate::UnityEngine::Quaternion, handFrames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::BeatSaber::RecPlay::PoseFrame>>>>, lastCutDirections: __il::Gc<__il::Il2CppArray<crate::GlobalNamespace::NoteCutDirection>>);
            static fn AddSliderHandFrames(slider: __il::Gc<crate::GlobalNamespace::SliderData>, noteLineCount: i32, cutStart: f32, cutEnd: f32, trackOrientation: crate::UnityEngine::Quaternion, handFrames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Collections::Generic::List_1<crate::BeatSaber::RecPlay::PoseFrame>>>>);
            static fn CreatePlayerPoseFrames(beatmap: __il::ByRef<crate::GlobalNamespace::AutoRecord_Beatmap>) -> crate::BeatSaber::RecPlay::PlayerPoseFrames;
            static fn LocateCutPosition(lineCount: i32, line: i32, layer: crate::GlobalNamespace::NoteLineLayer) -> crate::UnityEngine::Vector3;
            static fn _CreatePlayerPoseFrames_g__FixFrames_1_0(frames: __il::Gc<__il::Il2CppArray<crate::BeatSaber::RecPlay::PoseFrame>>) -> i32 = "<CreatePlayerPoseFrames>g__FixFrames|1_0";
        }
    }
}
#[cfg(feature = "cordl_class_AutoRecord+Beatmap")]
cordl_type! {
    #[il2cpp("", "AutoRecord/Beatmap", feature = "AutoRecord+Beatmap")]
    struct AutoRecord_Beatmap {
        fields {
            pub beatsPerMinute: f32,
            pub noteLineCount: i32,
            pub items: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::BeatmapDataItem>>>,
        }
    }
}
