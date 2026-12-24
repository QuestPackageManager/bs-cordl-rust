use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IStructuralComparable")]
cordl_type! {
    #[il2cpp("System.Collections", "IStructuralComparable", feature = "System+Collections+IStructuralComparable")]
    interface IStructuralComparable, contract = IStructuralComparable_Methods {
        methods {
            virtual(0) fn CompareTo(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IComparer>) -> i32;
        }
    }
}
