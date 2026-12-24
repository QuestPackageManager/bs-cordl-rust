use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ByteMatcher")]
cordl_type! {
    #[il2cpp("System", "ByteMatcher", feature = "System+ByteMatcher")]
    class ByteMatcher: __il::Il2CppObject {
        fields {
            pub map: __il::Gc<crate::System::Collections::Hashtable>,
            pub starts: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            inst fn AddMapping(key: crate::System::TermInfoStrings, val: __il::Gc<__il::Il2CppArray<u8>>);
            inst fn Match(buffer: __il::Gc<__il::Il2CppArray<__il::Il2CppChar>>, offset: i32, length: i32, used: __il::ByRefMut<i32>) -> crate::System::TermInfoStrings;
            ctor fn New();
            inst fn Sort();
            inst fn StartsWith(c: i32) -> bool;
            inst fn _ctor() = ".ctor";
        }
    }
}
