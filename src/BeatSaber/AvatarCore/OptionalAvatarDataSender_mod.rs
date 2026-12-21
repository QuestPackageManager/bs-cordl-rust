use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+OptionalAvatarDataSender")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "OptionalAvatarDataSender", feature = "BeatSaber+AvatarCore+OptionalAvatarDataSender")]
    class OptionalAvatarDataSender: __il::Il2CppObject {
        implements {
            crate::System::IDisposable,
        }
        fields {
            pub _avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>,
            pub _optionalAvatarDataSyncHandler: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSyncHandler>,
            pub _optionalAvatarDataProvider: __il::Gc<crate::BeatSaber::AvatarCore::IOptionalAvatarDataProvider>,
            pub _currentAvatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext,
            pub _selectedAvatarTypeId: __il::Gc<__il::Il2CppString>,
        }
        methods {
            inst fn Dispose();
            inst fn HandleOptionalAvatarDataProviderDataDidChange(data: crate::BeatSaber::AvatarCore::OptionalAvatarData);
            ctor fn New(avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>, optionalAvatarDataSyncHandler: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSyncHandler>);
            inst fn SetCurrentLocalAvatarDisplayContext(avatarDisplayContext: crate::BeatSaber::AvatarCore::AvatarDisplayContext);
            inst fn SetSelectedAvatarTypeId(selectedAvatarTypeId: __il::Gc<__il::Il2CppString>);
            inst fn _ctor(avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>, optionalAvatarDataSyncHandler: __il::Gc<crate::BeatSaber::AvatarCore::OptionalAvatarDataSyncHandler>) = ".ctor";
        }
    }
}
