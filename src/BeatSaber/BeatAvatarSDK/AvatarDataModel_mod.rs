use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+AvatarDataModel")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "AvatarDataModel", feature = "BeatSaber+BeatAvatarSDK+AvatarDataModel")]
    class AvatarDataModel: __il::Il2CppObject {
        fields {
            pub didChangeAvatarDataEvent: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>>>,
            pub didSaveAvatarDataEvent: __il::Gc<crate::System::Action>,
            pub didEndAvatarEditEvent: __il::Gc<crate::System::Action>,
            pub _avatarPartsModel: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarPartsModel>,
            pub _fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>,
            pub _avatarData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>,
            pub _avatarCreatedTask: __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>,
            pub _avatarOrigin: crate::BeatSaber::BeatAvatarSDK::AvatarOrigin,
            pub _isBeingEdited: bool,
        }
        consts {
            kAvatarDataFileName: &'static str = "AvatarData.dat";
        }
        methods {
            inst fn BeginEdit();
            inst fn CreateDefaultAvatarData() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>;
            inst fn CreateRandomAvatarData() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>;
            inst fn DeleteAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn DeleteAsyncInternal() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn EndEdit();
            inst fn Init();
            inst fn Load(avatarSaveData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSaveData>) -> bool;
            inst fn LoadAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            static fn LoadFromCurrentVersion(avatarSaveData: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSaveData>) -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>;
            static fn LoadFromSaveDataAsync(fileStorage: __il::Gc<crate::GlobalNamespace::IFileStorage>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarSaveData>>>;
            inst fn LoadInternalAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn ReportAvatarChanged();
            inst fn RequestIsAvatarCreatedAsync() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn SaveAccountAvatarAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SaveAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SaveGeneratedPlaceholderAsync() -> __il::Gc<crate::System::Threading::Tasks::Task>;
            inst fn SaveInternalAsync(origin: crate::BeatSaber::BeatAvatarSDK::AvatarOrigin) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            inst fn _ctor() = ".ctor";
            inst fn add_didChangeAvatarDataEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>>>);
            inst fn add_didEndAvatarEditEvent(value: __il::Gc<crate::System::Action>);
            inst fn add_didSaveAvatarDataEvent(value: __il::Gc<crate::System::Action>);
            inst fn get_avatarData() -> __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>;
            inst fn get_avatarOrigin() -> crate::BeatSaber::BeatAvatarSDK::AvatarOrigin;
            inst fn get_isBeingEdited() -> bool;
            inst fn remove_didChangeAvatarDataEvent(value: __il::Gc<crate::System::Action_1<__il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>>>);
            inst fn remove_didEndAvatarEditEvent(value: __il::Gc<crate::System::Action>);
            inst fn remove_didSaveAvatarDataEvent(value: __il::Gc<crate::System::Action>);
            inst fn set_avatarData(value: __il::Gc<crate::BeatSaber::BeatAvatarSDK::AvatarData>);
        }
    }
}
