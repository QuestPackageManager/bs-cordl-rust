use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Collections+Generic+EqualityComparer_1")]
cordl_type! {
    #[il2cpp("System.Collections.Generic", "EqualityComparer`1", feature = "System+Collections+Generic+EqualityComparer_1")]
    class EqualityComparer_1<T>: __il::Il2CppObject, contract = EqualityComparer_1_Methods {
        implements {
            crate::System::Collections::Generic::IEqualityComparer_1<T>,
            crate::System::Collections::IEqualityComparer,
        }
        methods {
            static fn CreateComparer() -> __il::Gc<crate::System::Collections::Generic::EqualityComparer_1<T>>;
            abstract(8) fn Equals(x: T, y: T) -> bool;
            abstract(9) fn GetHashCode(obj: T) -> i32;
            virtual(10) fn IndexOf(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32;
            virtual(11) fn LastIndexOf(array: __il::Gc<__il::Il2CppArray<T>>, value: T, startIndex: i32, count: i32) -> i32;
            ctor fn New();
            inst fn System_Collections_IEqualityComparer_Equals(x: __il::Gc<__il::Il2CppObject>, y: __il::Gc<__il::Il2CppObject>) -> bool = "System.Collections.IEqualityComparer.Equals";
            inst fn System_Collections_IEqualityComparer_GetHashCode(obj: __il::Gc<__il::Il2CppObject>) -> i32 = "System.Collections.IEqualityComparer.GetHashCode";
            inst fn _ctor() = ".ctor";
            static fn get_Default() -> __il::Gc<crate::System::Collections::Generic::EqualityComparer_1<T>>;
        }
    }
}
