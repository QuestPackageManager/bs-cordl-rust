use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuickPlaySongPacksDropdown")]
cordl_type! {
    #[il2cpp("", "QuickPlaySongPacksDropdown", feature = "QuickPlaySongPacksDropdown")]
    class QuickPlaySongPacksDropdown: crate::UnityEngine::MonoBehaviour, marker = UnityObject {
        fields {
            pub _simpleTextDropdown: __il::Gc<crate::HMUI::SimpleTextDropdown>,
            pub _songPackMasksModel: __il::Gc<crate::GlobalNamespace::SongPackMasksModel>,
            pub didSelectCellWithIdxEvent: __il::Gc<crate::System::Action_1<i32>>,
            pub _initialized: bool,
            pub _quickPlaySongPacksOverride: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride>,
            pub _data: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::QuickPlaySongPacksDropdown_SongPackMaskItem>>>,
        }
        types {
            #[cfg(feature = "QuickPlaySongPacksDropdown+SongPackMaskItem")]
            pub SongPackMaskItem = crate::GlobalNamespace::QuickPlaySongPacksDropdown_SongPackMaskItem;
        }
        methods {
            inst fn GetSelectedSerializedName() -> __il::Gc<__il::Il2CppString>;
            inst fn HandleSimpleTextDropdownDidSelectCellWithIdx(dropdownWithTableView: __il::Gc<crate::HMUI::DropdownWithTableView>, idx: i32);
            inst fn LazyInit();
            ctor fn New();
            inst fn OnDestroy();
            inst fn SelectCellWithSerializedName(serializedName: __il::Gc<__il::Il2CppString>);
            inst fn SetOverrideSongPacks(quickPlaySongPacksOverride: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride>);
            inst fn Start();
            inst fn _LazyInit_b__15_0(serializedName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::GlobalNamespace::QuickPlaySongPacksDropdown_SongPackMaskItem> = "<LazyInit>b__15_0";
            inst fn _LazyInit_b__15_1(pack: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_PredefinedPack>) -> __il::Gc<crate::GlobalNamespace::QuickPlaySongPacksDropdown_SongPackMaskItem> = "<LazyInit>b__15_1";
            inst fn _ctor() = ".ctor";
            inst fn add_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
            inst fn remove_didSelectCellWithIdxEvent(value: __il::Gc<crate::System::Action_1<i32>>);
        }
    }
}
#[cfg(feature = "cordl_class_QuickPlaySongPacksDropdown+SongPackMaskItem")]
cordl_type! {
    #[il2cpp("", "QuickPlaySongPacksDropdown/SongPackMaskItem", feature = "QuickPlaySongPacksDropdown+SongPackMaskItem")]
    class QuickPlaySongPacksDropdown_SongPackMaskItem: __il::Il2CppObject {
        fields {
            pub serializedName: __il::Gc<__il::Il2CppString>,
            pub localizedName: __il::Gc<__il::Il2CppString>,
            pub order: i32,
            pub songPackMask: crate::GlobalNamespace::SongPackMask,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
