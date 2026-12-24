use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+IChannelReceiver")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "IChannelReceiver", feature = "System+Runtime+Remoting+Channels+IChannelReceiver")]
    interface IChannelReceiver, contract = IChannelReceiver_Methods {
        implements {
            crate::System::Runtime::Remoting::Channels::IChannel,
        }
        methods {
            virtual(1) fn StartListening(data: __il::Gc<__il::Il2CppObject>);
            virtual(0) fn get_ChannelData() -> __il::Gc<__il::Il2CppObject>;
        }
    }
}
