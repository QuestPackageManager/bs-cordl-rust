use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_BeatSaber+BeatAvatarSDK+IAvatarPart")]
cordl_type! {
    #[il2cpp("BeatSaber.BeatAvatarSDK", "IAvatarPart", feature = "BeatSaber+BeatAvatarSDK+IAvatarPart")]
    interface IAvatarPart, contract = IAvatarPart_Methods {
        methods {
            virtual(0) fn get_id() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_localizationKey() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
