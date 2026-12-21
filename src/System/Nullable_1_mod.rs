use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Nullable_1")]
cordl_type! {
    #[il2cpp("System", "Nullable`1", feature = "System+Nullable_1")]
    struct Nullable_1<T> {
        fields {
            pub hasValue: bool,
            pub value: T,
        }
        methods {
            static fn Box(o: crate::System::Nullable_1<T>) -> __il::Gc<__il::Il2CppObject>;
            virtual(0) fn Equals(other: __il::Gc<__il::Il2CppObject>) -> bool;
            virtual(2) fn GetHashCode() -> i32;
            inst fn GetValueOrDefault_0() -> T = "GetValueOrDefault";
            inst fn GetValueOrDefault_T1(defaultValue: T) -> T = "GetValueOrDefault";
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            static fn Unbox(o: __il::Gc<__il::Il2CppObject>) -> crate::System::Nullable_1<T>;
            static fn UnboxExact(o: __il::Gc<__il::Il2CppObject>) -> crate::System::Nullable_1<T>;
            inst fn _ctor(value: T) = ".ctor";
            inst fn get_HasValue() -> bool;
            inst fn get_Value() -> T;
        }
    }
}
