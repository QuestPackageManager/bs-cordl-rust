use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Remoting+ChannelData")]
cordl_type! {
    #[il2cpp("System.Runtime.Remoting", "ChannelData", feature = "System+Runtime+Remoting+ChannelData")]
    class ChannelData: __il::Il2CppObject {
        fields {
            pub Ref: __il::Gc<__il::Il2CppString>,
            pub Type: __il::Gc<__il::Il2CppString>,
            pub Id: __il::Gc<__il::Il2CppString>,
            pub DelayLoadAsClientChannel: __il::Gc<__il::Il2CppString>,
            pub _serverProviders: __il::Gc<crate::System::Collections::ArrayList>,
            pub _clientProviders: __il::Gc<crate::System::Collections::ArrayList>,
            pub _customProperties: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn CopyFrom(other: __il::Gc<crate::System::Runtime::Remoting::ChannelData>);
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_ClientProviders() -> __il::Gc<crate::System::Collections::ArrayList>;
            inst fn get_CustomProperties() -> __il::Gc<crate::System::Collections::Hashtable>;
            inst fn get_ServerProviders() -> __il::Gc<crate::System::Collections::ArrayList>;
        }
    }
}
