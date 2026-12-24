use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+Channels+IClientChannelSinkProvider")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting.Channels", "IClientChannelSinkProvider", feature = "System+Runtime+Remoting+Channels+IClientChannelSinkProvider")]
    interface IClientChannelSinkProvider, contract = IClientChannelSinkProvider_Methods {
        methods {
            virtual(0) fn set_Next(value: __il::Gc<crate::System::Runtime::Remoting::Channels::IClientChannelSinkProvider>);
        }
    }
}
