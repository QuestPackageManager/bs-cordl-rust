use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Specialized+StringDictionary")]
cordl_type! {
    #[il2cpp("System.Collections.Specialized", "StringDictionary", feature = "System+Collections+Specialized+StringDictionary")]
    class StringDictionary: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerable,
        }
        fields {
            pub contents: __il::Gc<crate::System::Collections::Hashtable>,
        }
        methods {
            virtual(5) fn Add(key: __il::Gc<__il::Il2CppString>, value: __il::Gc<__il::Il2CppString>);
            virtual(6) fn GetEnumerator() -> __il::Gc<crate::System::Collections::IEnumerator>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
        }
    }
}
