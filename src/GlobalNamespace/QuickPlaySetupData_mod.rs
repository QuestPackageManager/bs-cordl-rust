use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_QuickPlaySetupData")]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupData", feature = "QuickPlaySetupData")]
    class QuickPlaySetupData: __il::Il2CppObject {
        fields {
            pub quickPlayAvailablePacksOverride: __il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride>,
        }
        types {
            #[cfg(feature = "QuickPlaySetupData+QuickPlaySongPacksOverride")]
            pub QuickPlaySongPacksOverride = crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_hasOverride() -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_QuickPlaySetupData+QuickPlaySongPacksOverride")]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupData/QuickPlaySongPacksOverride", feature = "QuickPlaySetupData+QuickPlaySongPacksOverride")]
    class QuickPlaySetupData_QuickPlaySongPacksOverride: __il::Il2CppObject {
        fields {
            pub predefinedPackIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_PredefinedPack>>>,
            pub localizedCustomPacks: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_LocalizedCustomPack>>>,
        }
        types {
            #[cfg(feature = "QuickPlaySetupData+QuickPlaySongPacksOverride+LocalizedCustomPack")]
            pub LocalizedCustomPack = crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_LocalizedCustomPack;
            #[cfg(feature = "QuickPlaySetupData+QuickPlaySongPacksOverride+LocalizedCustomPackName")]
            pub LocalizedCustomPackName = crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_LocalizedCustomPackName;
            #[cfg(feature = "QuickPlaySetupData+QuickPlaySongPacksOverride+PredefinedPack")]
            pub PredefinedPack = crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_PredefinedPack;
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_QuickPlaySetupData+QuickPlaySongPacksOverride+LocalizedCustomPack")]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupData/QuickPlaySongPacksOverride/LocalizedCustomPack", feature = "QuickPlaySetupData+QuickPlaySongPacksOverride+LocalizedCustomPack")]
    class QuickPlaySetupData_QuickPlaySongPacksOverride_LocalizedCustomPack: __il::Il2CppObject {
        fields {
            pub serializedName: __il::Gc<__il::Il2CppString>,
            pub order: i32,
            pub localizedNames: __il::Gc<__il::Il2CppArray<__il::Gc<crate::GlobalNamespace::QuickPlaySetupData_QuickPlaySongPacksOverride_LocalizedCustomPackName>>>,
            pub packIds: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<__il::Il2CppString>>>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(
    feature = "cordl_class_QuickPlaySetupData+QuickPlaySongPacksOverride+LocalizedCustomPackName"
)]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupData/QuickPlaySongPacksOverride/LocalizedCustomPackName", feature = "QuickPlaySetupData+QuickPlaySongPacksOverride+LocalizedCustomPackName")]
    class QuickPlaySetupData_QuickPlaySongPacksOverride_LocalizedCustomPackName: __il::Il2CppObject {
        fields {
            pub language: __il::Gc<__il::Il2CppString>,
            pub packName: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_QuickPlaySetupData+QuickPlaySongPacksOverride+PredefinedPack")]
cordl_type! {
    #[il2cpp("", "QuickPlaySetupData/QuickPlaySongPacksOverride/PredefinedPack", feature = "QuickPlaySetupData+QuickPlaySongPacksOverride+PredefinedPack")]
    class QuickPlaySetupData_QuickPlaySongPacksOverride_PredefinedPack: __il::Il2CppObject {
        fields {
            pub order: i32,
            pub packId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
