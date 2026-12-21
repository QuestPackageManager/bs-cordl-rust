use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+ChannelServices")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "ChannelServices", feature = "System+Runtime+Remoting+Channels+ChannelServices")]
    class ChannelServices: __il::Il2CppObject {
        methods {
            static fn CheckIncomingMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::ReturnMessage>;
            static fn CheckReturnMessage(callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, retMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            static fn CreateClientChannelSinkChain_IChannelSender_Il2CppString_Il2CppArray_ByRefMut1(sender: __il::Gc<crate::System::Runtime::Remoting::Channels::IChannelSender>, url: __il::Gc<__il::Il2CppString>, channelDataArray: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>, objectUri: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink> = "CreateClientChannelSinkChain";
            static fn CreateClientChannelSinkChain_Il2CppString_Il2CppObject_ByRefMut0(url: __il::Gc<__il::Il2CppString>, remoteChannelData: __il::Gc<__il::Il2CppObject>, objectUri: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink> = "CreateClientChannelSinkChain";
            static fn CreateProvider(prov: __il::Gc<crate::System::Runtime::Remoting::ProviderData>) -> __il::Gc<__il::Il2CppObject>;
            static fn GetCurrentChannelInfo() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            static fn IsLocalCall(callMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> bool;
            static fn RegisterChannelConfig(channel: __il::Gc<crate::System::Runtime::Remoting::ChannelData>);
            static fn RegisterChannel_IChannel0(chnl: __il::Gc<crate::System::Runtime::Remoting::Channels::IChannel>) = "RegisterChannel";
            static fn RegisterChannel__cordl_bool1(chnl: __il::Gc<crate::System::Runtime::Remoting::Channels::IChannel>, ensureSecurity: bool) = "RegisterChannel";
            static fn SyncDispatchMessage(msg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            static fn get_CrossContextChannel() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::CrossContextChannel>;
        }
    }
}
