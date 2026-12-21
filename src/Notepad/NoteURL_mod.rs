use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Notepad+NoteURL")]
cordl_type! {
    #[il2cpp("Notepad", "NoteURL", feature = "Notepad+NoteURL")]
    struct NoteURL {
        fields {
            pub name: __il::Gc<__il::Il2CppString>,
            pub url: __il::Gc<__il::Il2CppString>,
        }
    }
}
