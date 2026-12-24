use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Notepad+NoteSO")]
cordl_type! {
    #[il2cpp("Notepad", "NoteSO", feature = "Notepad+NoteSO")]
    class NoteSO: crate::UnityEngine::ScriptableObject, marker = UnityObject {
        fields {
            pub title: __il::Gc<__il::Il2CppString>,
            pub content: __il::Gc<__il::Il2CppString>,
            pub urls: __il::Gc<__il::Il2CppArray<crate::Notepad::NoteURL>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
