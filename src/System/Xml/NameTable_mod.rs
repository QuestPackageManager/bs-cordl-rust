use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+NameTable")]
cordl_type! {
    #[il2cpp("System.Xml", "NameTable", feature = "System+Xml+NameTable")]
    class NameTable: crate::System::Xml::XmlNameTable {
        fields {
            pub entries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Xml::NameTable_Entry>>>,
            pub count: i32,
            pub mask: i32,
            pub hashCodeRandomizer: i32,
        }
        types {
            #[cfg(feature = "System+Xml+NameTable+Entry")]
            pub Entry = crate::System::Xml::NameTable_Entry;
        }
        methods {
            inst fn AddEntry(str: __il::Gc<__il::Il2CppString>, hashCode: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(6) fn Add_Il2CppArray_i32_i32_1(key: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, len: i32) -> __il::Gc<__il::Il2CppString> = "Add";
            virtual(7) fn Add_Il2CppString0(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Add";
            virtual(4) fn Get_Il2CppArray_i32_i32_1(key: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, len: i32) -> __il::Gc<__il::Il2CppString> = "Get";
            virtual(5) fn Get_Il2CppString0(value: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString> = "Get";
            inst fn Grow();
            ctor fn New();
            static fn TextEquals(str1: __il::Gc<__il::Il2CppString>, str2: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, str2Start: i32, str2Length: i32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+Xml+NameTable+Entry")]
cordl_type! {
    #[il2cpp("System.Xml", "NameTable/Entry", feature = "System+Xml+NameTable+Entry")]
    class NameTable_Entry: __il::Il2CppObject {
        fields {
            pub str: __il::Gc<__il::Il2CppString>,
            pub hashCode: i32,
            pub next: __il::Gc<crate::System::Xml::NameTable_Entry>,
        }
        methods {
            ctor fn New(str: __il::Gc<__il::Il2CppString>, hashCode: i32, next: __il::Gc<crate::System::Xml::NameTable_Entry>);
            inst fn _ctor(str: __il::Gc<__il::Il2CppString>, hashCode: i32, next: __il::Gc<crate::System::Xml::NameTable_Entry>) = ".ctor";
        }
    }
}
