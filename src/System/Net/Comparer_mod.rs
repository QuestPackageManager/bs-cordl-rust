use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Net+Comparer")]
cordl_type! {
    #[il2cpp("System.Net", "Comparer", feature = "System+Net+Comparer")]
    class Comparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IComparer,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_IComparer_Compare(ol: __il::Gc<__il::Il2CppObject>, _cordl_or: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IComparer.Compare";
            inst fn _ctor() = ".ctor";
        }
    }
}
