use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+IChannelSender")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "IChannelSender", feature = "System+Runtime+Remoting+Channels+IChannelSender")]
    interface IChannelSender, contract = IChannelSender_Methods {
        implements {
            crate::System::Runtime::Remoting::Channels::IChannel,
        }
        methods {
            virtual(0) fn CreateMessageSink(url: __il::Gc<__il::Il2CppString>, remoteChannelData: __il::Gc<__il::Il2CppObject>, objectURI: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
        }
    }
}
