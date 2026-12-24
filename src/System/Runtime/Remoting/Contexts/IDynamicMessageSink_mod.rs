use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IDynamicMessageSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IDynamicMessageSink", feature = "System+Runtime+Remoting+Contexts+IDynamicMessageSink")]
    interface IDynamicMessageSink, contract = IDynamicMessageSink_Methods {
        methods {
            virtual(0) fn ProcessMessageFinish(replyMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, bCliSide: bool, bAsync: bool);
            virtual(1) fn ProcessMessageStart(reqMsg: __il::Gc<crate::System::Runtime::Remoting::Messaging::IMessage>, bCliSide: bool, bAsync: bool);
        }
    }
}
