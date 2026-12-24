use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPacksDropdown")]
cordl_type! {
    #[il2cpp("", "SongPacksDropdown", feature = "SongPacksDropdown")]
    class SongPacksDropdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub _initialized: bool,
            pub _songPackSerializedNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            inst fn GetIdxForSongPackMask(songPackMask: crate::GlobalNamespace::SongPackMask) -> i32;
            inst fn GetSelectedSongPackMask() -> crate::GlobalNamespace::SongPackMask;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn LazyInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SelectCellWithSongPackMask(songPackMask: crate::GlobalNamespace::SongPackMask);
            inst fn SetOverrideSongPacks(songPackSerializedNames: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>);
            inst fn Start();
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
