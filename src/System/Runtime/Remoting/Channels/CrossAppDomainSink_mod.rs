use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+CrossAppDomainSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "CrossAppDomainSink", feature = "System+Runtime+Remoting+Channels+CrossAppDomainSink")]
    class CrossAppDomainSink: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::Messaging::IMessageSink,
        }
        fields {
            pub _domainID: i32,
        }
        types {
            #[cfg(feature = "System+Runtime+Remoting+Channels+CrossAppDomainSink+ProcessMessageRes")]
            pub ProcessMessageRes = crate::System::Runtime::Remoting::Channels::CrossAppDomainSink_ProcessMessageRes;
        }
        methods {
            virtual(7) fn AsyncProcessMessage(reqMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, replySink: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageSink>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessageCtrl>;
            static fn GetSink(domainID: i32) -> __il::Gc<crate::System::Runtime::Remoting::Channels::CrossAppDomainSink>;
            ctor fn New(domainID: i32);
            static fn ProcessMessageInDomain(arrRequest: __il::Gc<__il::Il2CppArray<u8>>, cadMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodCallMessage>) -> crate::System::Runtime::Remoting::Channels::CrossAppDomainSink_ProcessMessageRes;
            inst fn SendAsyncMessage(data: __il::Gc<__il::Il2CppObject>);
            virtual(6) fn SyncProcessMessage(msgRequest: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>) -> __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>;
            inst fn _AsyncProcessMessage_b__10_0(data: __il::Gc<__il::Il2CppObject>) = "<AsyncProcessMessage>b__10_0";
            inst fn _ctor(domainID: i32) = ".ctor";
            inst fn get_TargetDomainId() -> i32;
        }
    }
}
#[cfg(
    feature = "cordl_class_System+Runtime+Remoting+Channels+CrossAppDomainSink+ProcessMessageRes"
)]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "CrossAppDomainSink/ProcessMessageRes", feature = "System+Runtime+Remoting+Channels+CrossAppDomainSink+ProcessMessageRes")]
    struct CrossAppDomainSink_ProcessMessageRes {
        fields {
            pub arrResponse: __il::Gc<__il::Il2CppArray<u8>>,
            pub cadMrm: __il::Gc<crate::System::Runtime::Remoting::Messaging::CADMethodReturnMessage>,
        }
    }
}
