use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BookmarksFoldersModel")]
cordl_type! {
    #[il2cpp("", "BookmarksFoldersModel", feature = "BookmarksFoldersModel")]
    class BookmarksFoldersModel: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub myFolders: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub _bookmarksFolders: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FileBrowserItem>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_bookmarksFolders() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::FileBrowserItem>>>;
        }
    }
}
