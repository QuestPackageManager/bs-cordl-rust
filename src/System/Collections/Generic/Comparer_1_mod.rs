use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+Comparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "Comparer`1", feature = "System+Collections+Generic+Comparer_1")]
    class Comparer_1<T>: __il::Il2CppObject, contract = Comparer_1_Methods {
        implements {
            crate::System::Collections::Generic::IComparer_1<T>,
            crate::System::Collections::IComparer,
        }
        methods {
            abstract(6) fn Compare(x: T, y: T) -> i32;
            static fn CreateComparer() -> __il::Gc<crate::System::Collections::Generic::Comparer_1<T>>;
            ctor fn New();
            inst fn System_Collections_IComparer_Compare(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IComparer.Compare";
            inst fn _ctor() = ".ctor";
            static fn get_Default() -> __il::Gc<crate::System::Collections::Generic::Comparer_1<T>>;
        }
    }
}
