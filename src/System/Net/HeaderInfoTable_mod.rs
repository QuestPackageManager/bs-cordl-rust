use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+HeaderInfoTable")]
cordl_type! {
    #[il2cpp("System.Net", "HeaderInfoTable", feature = "System+Net+HeaderInfoTable")]
    class HeaderInfoTable: __il::Il2CppObject {
        methods {
            ctor fn New();
            static fn ParseMultiValue(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            static fn ParseSingleValue(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppString>>>;
            inst fn _ctor() = ".ctor";
            inst fn get_Item(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<crate::System::Net::HeaderInfo>;
        }
    }
}
