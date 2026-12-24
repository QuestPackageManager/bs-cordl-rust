use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+IStructuralEquatable")]
cordl_type! {
    #[il2cpp("System.Collections", "IStructuralEquatable", feature = "System+Collections+IStructuralEquatable")]
    interface IStructuralEquatable, contract = IStructuralEquatable_Methods {
        methods {
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>, comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> bool;
            virtual(1) fn GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32;
        }
    }
}
