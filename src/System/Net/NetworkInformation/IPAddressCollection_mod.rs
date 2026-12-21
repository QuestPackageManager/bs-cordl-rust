use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+IPAddressCollection")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "IPAddressCollection", feature = "System+Net+NetworkInformation+IPAddressCollection")]
    class IPAddressCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::IPAddress>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Net::IPAddress>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub addresses: __il::Gc<crate::System::Collections::ObjectModel::Collection_1<__il::Gc<crate::System::Net::IPAddress>>>,
        }
        methods {
            virtual(16) fn Add(address: __il::Gc<crate::System::Net::IPAddress>);
            virtual(20) fn Clear();
            virtual(17) fn Contains(address: __il::Gc<crate::System::Net::IPAddress>) -> bool;
            virtual(13) fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::IPAddress>>>, offset: i32);
            virtual(18) fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Net::IPAddress>>>;
            inst fn InternalAdd(address: __il::Gc<crate::System::Net::IPAddress>);
            ctor fn New();
            virtual(19) fn Remove(address: __il::Gc<crate::System::Net::IPAddress>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_Count() -> i32;
            virtual(15) fn get_IsReadOnly() -> bool;
        }
    }
}
