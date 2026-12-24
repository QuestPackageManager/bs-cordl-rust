use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_NoteDebrisPoolInstaller")]
cordl_type! {
    #[il2cpp("", "NoteDebrisPoolInstaller", feature = "NoteDebrisPoolInstaller")]
    class NoteDebrisPoolInstaller: crate::Zenject::ScriptableObjectInstaller, marker = UnityObject {
        fields {
            pub _normalNoteDebrisHDPrefab: __il::Gc<crate::GlobalNamespace::NoteDebris>,
            pub _normalNoteDebrisLWPrefab: __il::Gc<crate::GlobalNamespace::NoteDebris>,
            pub _burstSliderHeadNoteDebrisHDPrefab: __il::Gc<crate::GlobalNamespace::NoteDebris>,
            pub _burstSliderHeadNoteDebrisLWPrefab: __il::Gc<crate::GlobalNamespace::NoteDebris>,
            pub _burstSliderElementNoteHDPrefab: __il::Gc<crate::GlobalNamespace::NoteDebris>,
            pub _burstSliderElementNoteLWPrefab: __il::Gc<crate::GlobalNamespace::NoteDebris>,
            pub _noteDebrisHDConditionVariable: __il::Gc<crate::GlobalNamespace::BoolSO>,
        }
        methods {
            virtual(6) fn InstallBindings();
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
