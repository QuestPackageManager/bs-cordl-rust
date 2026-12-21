use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_SR")]
cordl_type! {
    #[il2cpp("", "SR", feature = "SR")]
    class SR: __il::Il2CppObject {
        methods {
            static fn Format_Il2CppObject1(resourceFormat: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>, p2: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppObject_Il2CppObject2(resourceFormat: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>, p2: __il::Gc<__il::Il2CppObject>, p3: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn Format_Il2CppString_Il2CppObject0(resourceFormat: __il::Gc<__il::Il2CppString>, p1: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppString> = "Format";
            static fn GetResourceString(str: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            static fn GetString_CultureInfo_Il2CppString_Il2CppArray1(culture: __il::Gc<crate::System::Globalization::CultureInfo>, name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_Il2CppString2(name: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "GetString";
            static fn GetString_Il2CppString_Il2CppArray0(name: __il::Gc<__il::Il2CppString>, args: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>) -> __il::Gc<__il::Il2CppString> = "GetString";
        }
    }
}
