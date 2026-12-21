use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SongPackMasksModel")]
cordl_type! {
    #[il2cpp("", "SongPackMasksModel", feature = "SongPackMasksModel")]
    class SongPackMasksModel: __il::Il2CppObject {
        fields {
            pub content: __il::Gc<crate::GlobalNamespace::SongPackMasksModelSO>,
            pub allSongPackMask: crate::GlobalNamespace::SongPackMask,
            pub _beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>,
            pub _songPackSerializedNameToMaskInfoDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<__il::Il2CppString>, crate::GlobalNamespace::SongPackMasksModel_MaskInfo>>,
            pub _songPackMaskToSerializedNameDict: __il::Gc<crate::System::Collections::Generic::Dictionary_2<crate::GlobalNamespace::SongPackMask, __il::Gc<__il::Il2CppString>>>,
        }
        types {
            #[cfg(feature = "SongPackMasksModel+LocalizedText")]
            pub LocalizedText = crate::GlobalNamespace::SongPackMasksModel_LocalizedText;
            #[cfg(feature = "SongPackMasksModel+MaskInfo")]
            pub MaskInfo = crate::GlobalNamespace::SongPackMasksModel_MaskInfo;
        }
        methods {
            inst fn GetSongPackMaskText(songPackMask: crate::GlobalNamespace::SongPackMask) -> crate::GlobalNamespace::SongPackMasksModel_LocalizedText;
            inst fn Init();
            ctor fn New(songPackMasks: __il::Gc<crate::GlobalNamespace::SongPackMasksModelSO>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>);
            inst fn ToLocalizedName(serializedName: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::SongPackMasksModel_LocalizedText;
            inst fn ToSerializedName(songPackMask: crate::GlobalNamespace::SongPackMask) -> __il::Gc<__il::Il2CppString>;
            inst fn ToSongPackMask(serializedName: __il::Gc<__il::Il2CppString>) -> crate::GlobalNamespace::SongPackMask;
            inst fn _ctor(songPackMasks: __il::Gc<crate::GlobalNamespace::SongPackMasksModelSO>, beatmapLevelsModel: __il::Gc<crate::GlobalNamespace::BeatmapLevelsModel>) = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_SongPackMasksModel+LocalizedText")]
cordl_type! {
    #[il2cpp("", "SongPackMasksModel/LocalizedText", feature = "SongPackMasksModel+LocalizedText")]
    struct SongPackMasksModel_LocalizedText {
        fields {
            pub textKey: __il::Gc<__il::Il2CppString>,
            pub isPlural: bool,
        }
        methods {
            inst fn _ctor(textKey: __il::Gc<__il::Il2CppString>, isPlural: bool) = ".ctor";
            inst fn get_text() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
#[cfg(feature = "cordl_class_SongPackMasksModel+MaskInfo")]
cordl_type! {
    #[il2cpp("", "SongPackMasksModel/MaskInfo", feature = "SongPackMasksModel+MaskInfo")]
    struct SongPackMasksModel_MaskInfo {
        fields {
            pub localizedText: crate::GlobalNamespace::SongPackMasksModel_LocalizedText,
            pub mask: crate::GlobalNamespace::SongPackMask,
        }
        methods {
            inst fn _ctor(localizedText: crate::GlobalNamespace::SongPackMasksModel_LocalizedText, mask: crate::GlobalNamespace::SongPackMask) = ".ctor";
        }
    }
}
