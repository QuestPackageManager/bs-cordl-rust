use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+CrossAppDomainChannel")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "CrossAppDomainChannel", feature = "System+Runtime+Remoting+Channels+CrossAppDomainChannel")]
    class CrossAppDomainChannel: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Channels::IChannel,
            crate::System::Runtime::Remoting::Channels::IChannelReceiver,
            crate::System::Runtime::Remoting::Channels::IChannelSender,
        }
        methods {
            virtual(13) fn CreateMessageSink(url: __il::Gc<__il::Il2CppString>, data: __il::Gc<__il::Il2CppObject>, uri: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>;
            ctor fn New();
            static fn RegisterCrossAppDomainChannel();
            virtual(12) fn StartListening(data: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            virtual(11) fn get_ChannelData() -> __il::Gc<__il::Il2CppObject>;
            virtual(9) fn get_ChannelName() -> __il::Gc<__il::Il2CppString>;
            virtual(10) fn get_ChannelPriority() -> i32;
        }
    }
}
