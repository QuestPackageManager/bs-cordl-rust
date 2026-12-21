use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+ComponentModel+WeakHashtable")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "WeakHashtable", feature = "System+ComponentModel+WeakHashtable")]
    class WeakHashtable: crate::System::Collections::Hashtable {
        types {
            #[cfg(feature = "System+ComponentModel+WeakHashtable+WeakKeyComparer")]
            pub WeakKeyComparer = crate::System::ComponentModel::WeakHashtable_WeakKeyComparer;
        }
        methods {
            virtual(24) fn Clear();
            ctor fn New();
            virtual(39) fn Remove(key: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
        }
    }
}
#[cfg(feature = "cordl_class_System+ComponentModel+WeakHashtable+WeakKeyComparer")]
cordl_type! {
    #[il2cpp("System.ComponentModel", "WeakHashtable/WeakKeyComparer", feature = "System+ComponentModel+WeakHashtable+WeakKeyComparer")]
    class WeakHashtable_WeakKeyComparer: __il::Il2CppObject {
        implements {
            crate::System::Collections::IEqualityComparer,
        }
        methods {
            ctor fn New();
            inst fn System_Collections_IEqualityComparer_Equals(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IEqualityComparer.Equals";
            inst fn System_Collections_IEqualityComparer_GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IEqualityComparer.GetHashCode";
            inst fn _ctor() = ".ctor";
        }
    }
}
