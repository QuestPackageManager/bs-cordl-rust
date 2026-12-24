use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Notepad+NotepadComponent")]
cordl_type! {
    #[il2cpp("Notepad", "NotepadComponent", feature = "Notepad+NotepadComponent")]
    class NotepadComponent: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub note: __il::Gc<crate::Notepad::NoteSO>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
