use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Xml+EmptyEnumerator")]
cordl_type! {
    #[il2cpp("System.Xml", "EmptyEnumerator", feature = "System+Xml+EmptyEnumerator")]
    class EmptyEnumerator: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEnumerator,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_IEnumerator_MoveNext() -> bool = "System.Collections.IEnumerator.MoveNext";
            inst fn System_Collections_IEnumerator_Reset() = "System.Collections.IEnumerator.Reset";
            inst fn System_Collections_IEnumerator_get_Current() -> __il::Gc<__il::Il2CppObject> = "System.Collections.IEnumerator.get_Current";
            inst fn _ctor() = ".ctor";
        }
    }
}
