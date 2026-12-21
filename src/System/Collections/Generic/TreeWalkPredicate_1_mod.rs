use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+TreeWalkPredicate_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "TreeWalkPredicate`1", feature = "System+Collections+Generic+TreeWalkPredicate_1")]
    class TreeWalkPredicate_1<T>: crate::System::MulticastDelegate {
        methods {
            virtual(13) fn Invoke(node: __il::Gc<crate::System::Collections::Generic::SortedSet_1_Node<T>>) -> bool;
            ctor fn New(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr);
            inst fn _ctor(object: __il::Gc<__il::Il2CppObject>, method: crate::System::IntPtr) = ".ctor";
        }
    }
}
