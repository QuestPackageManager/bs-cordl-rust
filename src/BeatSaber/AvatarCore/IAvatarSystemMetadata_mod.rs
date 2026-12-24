use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+AvatarCore+IAvatarSystemMetadata")]
cordl_type! {
    #[il2cpp("BeatSaber.AvatarCore", "IAvatarSystemMetadata", feature = "BeatSaber+AvatarCore+IAvatarSystemMetadata")]
    interface IAvatarSystemMetadata, contract = IAvatarSystemMetadata_Methods {
        methods {
            virtual(1) fn get_avatarCreated() -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            virtual(0) fn get_typeIdentifier() -> crate::BeatSaber::AvatarCore::AvatarSystemIdentifier;
        }
    }
}
