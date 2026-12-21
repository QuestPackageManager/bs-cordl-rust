use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+NetworkInformation+UnicastIPAddressInformationCollection")]
cordl_type! {
    #[il2cpp("System.Net.NetworkInformation", "UnicastIPAddressInformationCollection", feature = "System+Net+NetworkInformation+UnicastIPAddressInformationCollection")]
    class UnicastIPAddressInformationCollection: __il::Il2CppObject {
        implements {
            crate::System::Collections::Generic::ICollection_1<__il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>>,
            crate::System::Collections::Generic::IEnumerable_1<__il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>>,
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub addresses: __il::Gc<crate::System::Collections::ObjectModel::Collection_1<__il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>>>,
        }
        methods {
            virtual(16) fn Add(address: __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>);
            virtual(20) fn Clear();
            virtual(17) fn Contains(address: __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>) -> bool;
            virtual(13) fn CopyTo(array: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>>>, offset: i32);
            virtual(18) fn GetEnumerator() -> __il::Gc<crate::System::Collections::Generic::IEnumerator_1<__il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>>>;
            inst fn InternalAdd(address: __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>);
            ctor fn New();
            virtual(19) fn Remove(address: __il::Gc<crate::System::Net::NetworkInformation::UnicastIPAddressInformation>) -> bool;
            inst fn System_Collections_IEnumerable_GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator> = "System.Collections.IEnumerable.GetEnumerator";
            inst fn _ctor() = ".ctor";
            virtual(14) fn get_Count() -> i32;
            virtual(15) fn get_IsReadOnly() -> bool;
        }
    }
}
