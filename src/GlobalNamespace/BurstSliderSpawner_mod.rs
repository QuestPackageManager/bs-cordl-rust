use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BurstSliderSpawner")]
cordl_type! {
    #[il2cpp("", "BurstSliderSpawner", feature = "BurstSliderSpawner")]
    class BurstSliderSpawner: __il::Il2CppObject {
        types {
            #[cfg(feature = "BurstSliderSpawner+ProcessNoteDataDelegate")]
            pub ProcessNoteDataDelegate = crate::GlobalNamespace::BurstSliderSpawner_ProcessNoteDataDelegate;
        }
        methods {
            static fn BezierCurve(p0: crate::UnityEngine::Vector2, p1: crate::UnityEngine::Vector2, p2: crate::UnityEngine::Vector2, t: f32, pos: __il::ByRefMut<crate::UnityEngine::Vector2>, tangent: __il::ByRefMut<crate::UnityEngine::Vector2>);
            static fn ProcessSliderData(sliderData: __il::Gc<crate::GlobalNamespace::SliderData>, sliderSpawnData: __il::ByRef<crate::GlobalNamespace::SliderSpawnData>, forceIsFirstNote: bool, variableMovementDataProvider: __il::Gc<crate::GlobalNamespace::VariableMovementDataProvider>, processNoteData: __il::Gc<crate::GlobalNamespace::BurstSliderSpawner_ProcessNoteDataDelegate>);
        }
    }
}
#[cfg(feature = "cordl_class_BurstSliderSpawner+ProcessNoteDataDelegate")]
cordl_type! {
    #[il2cpp("", "BurstSliderSpawner/ProcessNoteDataDelegate", feature = "BurstSliderSpawner+ProcessNoteDataDelegate")]
    class BurstSliderSpawner_ProcessNoteDataDelegate: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNote: bool, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, result: __il::Gc<crate::System::IAsyncResult>);
            virtual(13) fn Invoke(noteData: __il::Gc<crate::GlobalNamespace::NoteData>, noteSpawnData: __il::ByRef<crate::GlobalNamespace::NoteSpawnData>, forceIsFirstNote: bool);
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
