use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+IPHostEntry")]
cordl_type! {
    #[il2cpp("System.Net", "IPHostEntry", feature = "System+Net+IPHostEntry")]
    class IPHostEntry: __il::Il2CppObject {
        fields {
            pub hostName: __il::Gc<__il::Il2CppString>,
            pub aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>,
            pub addressList: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>,
            pub isTrustedHost: bool,
        }
        methods {
            ctor fn New();
            inst fn _ctor() = ".ctor";
            inst fn get_AddressList() -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
            inst fn get_HostName() -> __il::Gc<__il::Il2CppString>;
            inst fn set_AddressList(value: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>);
            inst fn set_Aliases(value: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>);
            inst fn set_HostName(value: __il::Gc<__il::Il2CppString>);
        }
    }
}
