use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Runtime+Serialization+SR")]
cordl_type! {
    #[il2cpp("System.Runtime.Serialization", "SR", feature = "System+Runtime+Serialization+SR")]
    class SR: __il::Il2CppObject {
        methods {
            static fn GetString_CultureInfo_Il2CppString_Il2CppArray1(culture: __il::Gc<crate::System::Globalization::CultureInfo>, name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_Il2CppString2(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_Il2CppString_Il2CppArray0(name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetString";
        }
    }
}
