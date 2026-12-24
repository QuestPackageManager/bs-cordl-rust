use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+IChannel")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "IChannel", feature = "System+Runtime+Remoting+Channels+IChannel")]
    interface IChannel, contract = IChannel_Methods {
        methods {
            virtual(0) fn get_ChannelName() -> __il::Gc<__il::Il2CppString>;
            virtual(1) fn get_ChannelPriority() -> i32;
        }
    }
}
