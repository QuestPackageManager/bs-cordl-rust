use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ChannelInfo")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ChannelInfo", feature = "System+Runtime+Remoting+ChannelInfo")]
    class ChannelInfo: __il::Il2CppObject {
        implements {
            crate::System::Runtime::Remoting::IChannelInfo,
        }
        fields {
            pub channelData: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
        }
        methods {
            ctor fn New_0();
            ctor fn New_Il2CppObject1(remoteChannelData: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor_0() = ".ctor";
            inst fn _ctor_Il2CppObject1(remoteChannelData: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn get_ChannelData() -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
        }
    }
}
