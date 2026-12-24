use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+IServerChannelSinkProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "IServerChannelSinkProvider", feature = "System+Runtime+Remoting+Channels+IServerChannelSinkProvider")]
    interface IServerChannelSinkProvider, contract = IServerChannelSinkProvider_Methods {
        methods {
            virtual(0) fn set_Next(value: __il::Gc<crate::System::Runtime::Remoting::Channels::IServerChannelSinkProvider>);
        }
    }
}
