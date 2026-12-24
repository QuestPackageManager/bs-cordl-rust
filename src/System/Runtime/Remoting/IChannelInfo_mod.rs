use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+IChannelInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "IChannelInfo", feature = "System+Runtime+Remoting+IChannelInfo")]
    interface IChannelInfo, contract = IChannelInfo_Methods {
        methods {
            virtual(0) fn get_ChannelData() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}
