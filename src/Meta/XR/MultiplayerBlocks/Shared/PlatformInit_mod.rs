use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Shared+PlatformInit")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Shared", "PlatformInit", feature = "Meta+XR+MultiplayerBlocks+Shared+PlatformInit")]
    class PlatformInit: __il::Il2CppObject {
        methods {
            static fn GetEntitlementInformation(callback: __il::Gc<crate::System::Action_1<crate::Meta::XR::MultiplayerBlocks::Shared::PlatformInfo>>);
            static fn get_status() -> crate::Meta::XR::MultiplayerBlocks::Shared::BBPlatformInitStatus;
            static fn set_status(value: crate::Meta::XR::MultiplayerBlocks::Shared::BBPlatformInitStatus);
        }
    }
}
