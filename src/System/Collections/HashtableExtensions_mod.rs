use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+HashtableExtensions")]
cordl_type! {
    #[il2cpp("System.Collections", "HashtableExtensions", feature = "System+Collections+HashtableExtensions")]
    class HashtableExtensions: __il::Il2CppObject {
        methods {
            static fn TryGetValue<T>(table: __il::Gc<crate::System::Collections::Hashtable>, key: __il::Gc<__il::Il2CppObject>, value: __il::ByRefMut<T>) -> bool;
        }
    }
}
