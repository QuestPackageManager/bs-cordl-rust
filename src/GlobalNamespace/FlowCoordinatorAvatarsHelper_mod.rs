use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_FlowCoordinatorAvatarsHelper")]
cordl_type! {
    #[il2cpp("", "FlowCoordinatorAvatarsHelper", feature = "FlowCoordinatorAvatarsHelper")]
    class FlowCoordinatorAvatarsHelper: __il::Il2CppObject {
        methods {
            static fn HasUserSelectedAvatarSystemWithCreatedAvatar(avatarSystemCollection: __il::Gc<crate::BeatSaber::AvatarCore::AvatarSystemCollection>, playerDataModel: __il::Gc<crate::GlobalNamespace::PlayerDataModel>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<bool>>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
