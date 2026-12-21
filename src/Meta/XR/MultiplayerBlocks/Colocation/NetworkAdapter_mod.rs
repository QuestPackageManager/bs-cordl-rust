use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Meta+XR+MultiplayerBlocks+Colocation+NetworkAdapter")]
cordl_type! {
    #[il2cpp("Meta.XR.MultiplayerBlocks.Colocation", "NetworkAdapter", feature = "Meta+XR+MultiplayerBlocks+Colocation+NetworkAdapter")]
    class NetworkAdapter: __il::Il2CppObject {
        methods {
            static fn SetConfig(networkData: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkData>, networkMessenger: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkMessenger>);
            static fn get_NetworkData() -> __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkData>;
            static fn get_NetworkMessenger() -> __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkMessenger>;
            static fn set_NetworkData(value: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkData>);
            static fn set_NetworkMessenger(value: __il::Gc<crate::Meta::XR::MultiplayerBlocks::Colocation::INetworkMessenger>);
        }
    }
}
