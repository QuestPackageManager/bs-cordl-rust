use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_Newtonsoft+Json+DefaultJsonNameTable")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "DefaultJsonNameTable", feature = "Newtonsoft+Json+DefaultJsonNameTable")]
    class DefaultJsonNameTable: crate::Newtonsoft::Json::JsonNameTable {
        fields {
            pub _count: i32,
            pub _entries: __il::Gc<__il::Il2CppArray<__il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable_Entry>>>,
            pub _mask: i32,
        }
        types {
            #[cfg(feature = "Newtonsoft+Json+DefaultJsonNameTable+Entry")]
            pub Entry = crate::Newtonsoft::Json::DefaultJsonNameTable_Entry;
        }
        methods {
            inst fn Add(key: __il::Gc<__il::Il2CppString>) -> __il::Gc<__il::Il2CppString>;
            inst fn AddEntry(str: __il::Gc<__il::Il2CppString>, hashCode: i32) -> __il::Gc<__il::Il2CppString>;
            virtual(4) fn Get(key: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, start: i32, length: i32) -> __il::Gc<__il::Il2CppString>;
            inst fn Grow();
            ctor fn New();
            static fn TextEquals(str1: __il::Gc<__il::Il2CppString>, str2: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, str2Start: i32, str2Length: i32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_Newtonsoft+Json+DefaultJsonNameTable+Entry")]
cordl_type! {
    #[il2cpp("Newtonsoft.Json", "DefaultJsonNameTable/Entry", feature = "Newtonsoft+Json+DefaultJsonNameTable+Entry")]
    class DefaultJsonNameTable_Entry: __il::Il2CppObject {
        fields {
            pub Value: __il::Gc<__il::Il2CppString>,
            pub HashCode: i32,
            pub Next: __il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable_Entry>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppString>, hashCode: i32, next: __il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable_Entry>);
            inst fn _ctor(value: __il::Gc<__il::Il2CppString>, hashCode: i32, next: __il::Gc<crate::Newtonsoft::Json::DefaultJsonNameTable_Entry>) = ".ctor";
        }
    }
}
