use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+IValueTupleInternal")]
cordl_type! {
    #[il2cpp("System", "IValueTupleInternal", feature = "System+IValueTupleInternal")]
    interface IValueTupleInternal, contract = IValueTupleInternal_Methods {
        implements {
            crate::System::Runtime::CompilerServices::ITuple,
        }
        methods {
            virtual(0) fn GetHashCode(comparer: __il::Gc<crate::System::Collections::IEqualityComparer>) -> i32;
            virtual(1) fn ToStringEnd() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
