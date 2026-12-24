use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPackMasksModelSO")]
cordl_type! {
    #[il2cpp("", "SongPackMasksModelSO", feature = "SongPackMasksModelSO")]
    class SongPackMasksModelSO: crate::GlobalNamespace::PersistentScriptableObject, marker = UnityObject {
        fields {
            pub _defaultSongPackMaskItems: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
            pub _customSongPackMaskItems: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SongPackMasksModelItem>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_customSongPackMaskItems() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::SongPackMasksModelItem>>>;
            inst fn get_defaultSongPackMaskItems() -> __il::Gc<crate::System::Collections::Generic::IReadOnlyList_1<__il::Gc<__il::Il2CppString>>>;
        }
    }
}
