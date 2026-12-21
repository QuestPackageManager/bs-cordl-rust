use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Dns")]
cordl_type! {
    #[il2cpp("System.Net", "Dns", feature = "System+Net+Dns")]
    class Dns: __il::Il2CppObject {
        types {
            #[cfg(feature = "System+Net+Dns+GetHostAddressesCallback")]
            pub GetHostAddressesCallback = crate::System::Net::Dns_GetHostAddressesCallback;
        }
        methods {
            static fn BeginGetHostAddresses(hostNameOrAddress: __il::Gc<__il::Il2CppString>, requestCallback: __il::Gc<crate::System::AsyncCallback>, state: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            static fn EndGetHostAddresses(asyncResult: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
            static fn Error_11001(hostName: __il::Gc<__il::Il2CppString>);
            static fn GetHostAddresses(hostNameOrAddress: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
            static fn GetHostAddressesAsync(hostNameOrAddress: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Threading::Tasks::Task_1<__il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>>>;
            static fn GetHostByAddr_icall(addr: __il::Gc<__il::Il2CppString>, h_name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, h_aliases: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, h_addr_list: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, hint: i32) -> bool;
            static fn GetHostByAddressFromString(address: __il::Gc<__il::Il2CppString>, parse: bool) -> __il::Gc<crate::System::Net::IPHostEntry>;
            static fn GetHostByName(hostName: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::IPHostEntry>;
            static fn GetHostByName_icall(host: __il::Gc<__il::Il2CppString>, h_name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>, h_aliases: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, h_addr_list: __il::ByRefMut<__il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>>, hint: i32) -> bool;
            static fn GetHostEntry_IPAddress1(address: __il::Gc<crate::System::Net::IPAddress>) -> __il::Gc<crate::System::Net::IPHostEntry> = "GetHostEntry";
            static fn GetHostEntry_Il2CppString0(hostNameOrAddress: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::IPHostEntry> = "GetHostEntry";
            static fn GetHostName() -> __il::Gc<__il::Il2CppString>;
            static fn GetHostName_icall(h_name: __il::ByRefMut<__il::Gc<__il::Il2CppString>>) -> bool;
            static fn hostent_to_IPHostEntry(originalHostName: __il::Gc<__il::Il2CppString>, h_name: __il::Gc<__il::Il2CppString>, h_aliases: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>, h_addrlist: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>) -> __il::Gc<crate::System::Net::IPHostEntry>;
        }
    }
}
#[cfg(feature = "cordl_class_System+Net+Dns+GetHostAddressesCallback")]
cordl_type! {
    #[il2cpp("System.Net", "Dns/GetHostAddressesCallback", feature = "System+Net+Dns+GetHostAddressesCallback")]
    class Dns_GetHostAddressesCallback: crate::System::MulticastDelegate {
        methods {
            virtual(14) fn BeginInvoke(hostName: __il::Gc<__il::Il2CppString>, callback: __il::Gc<crate::System::AsyncCallback>, object: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::IAsyncResult>;
            virtual(15) fn EndInvoke(result: __il::Gc<crate::System::IAsyncResult>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
            virtual(13) fn Invoke(hostName: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
