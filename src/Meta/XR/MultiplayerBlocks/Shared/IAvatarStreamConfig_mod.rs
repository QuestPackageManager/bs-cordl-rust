use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+IAvatarStreamConfig")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "IAvatarStreamConfig", feature = "Meta+XR+MultiplayerBlocks+Shared+IAvatarStreamConfig")]
    interface IAvatarStreamConfig, contract = IAvatarStreamConfig_Methods {
        methods {
            virtual(0) fn SetAvatarStreamLOD(lod: crate::Meta::XR::MultiplayerBlocks::Shared::AvatarStreamLOD);
            virtual(1) fn SetAvatarUpdateIntervalInS(interval: f32);
        }
    }
}
