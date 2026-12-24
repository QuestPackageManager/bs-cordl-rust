use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Contexts+IContributeDynamicSink")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Contexts", "IContributeDynamicSink", feature = "System+Runtime+Remoting+Contexts+IContributeDynamicSink")]
    interface IContributeDynamicSink, contract = IContributeDynamicSink_Methods {
        methods {
            virtual(0) fn GetDynamicSink() -> __il::Gc<crate::System::Runtime::Remoting::Contexts::IDynamicMessageSink>;
        }
    }
}
