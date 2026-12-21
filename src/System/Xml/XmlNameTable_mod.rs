use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+XmlNameTable")]
cordl_type! {
    #[il2cpp("System.Xml", "XmlNameTable", feature = "System+Xml+XmlNameTable")]
    class XmlNameTable: __il::Il2CppObject {
        methods {
            virtual(6) fn Add_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<char>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "Add";
            virtual(7) fn Add_Il2CppString1(array: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Add";
            virtual(4) fn Get_Il2CppArray_i32_i32_0(array: __il::Gc<__il::Il2CppArray<char>>, offset: i32, length: i32) -> __il::Gc<__il::Il2CppString> = "Get";
            virtual(5) fn Get_Il2CppString1(array: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Get";
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
