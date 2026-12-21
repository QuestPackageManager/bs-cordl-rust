use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Numerics+Vector_1")]
cordl_type! {
    #[il2cpp("System.Numerics", "Vector`1", feature = "System+Numerics+Vector_1")]
    struct Vector_1<T> {
        implements {
            crate::System::IEquatable_1<crate::System::Numerics::Vector_1<T>>,
            crate::System::IFormattable,
        }
        fields {
            pub _cordl_register: crate::System::Numerics::Register,
        }
        types {
            #[cfg(feature = "System+Numerics+Vector_1+VectorSizeHelper")]
            pub VectorSizeHelper = crate::System::Numerics::Vector_1_VectorSizeHelper<T>;
        }
        methods {
            virtual(0) fn Equals_Il2CppObject0(obj: __il::Gc<__il::Il2CppObject>) -> bool = "Equals";
            inst fn Equals_Vector_1_1(other: crate::System::Numerics::Vector_1<T>) -> bool = "Equals";
            static fn Equals_Vector_1_Vector_1_2(left: crate::System::Numerics::Vector_1<T>, right: crate::System::Numerics::Vector_1<T>) -> crate::System::Numerics::Vector_1<T> = "Equals";
            static fn GetAllBitsSetValue() -> T;
            virtual(2) fn GetHashCode() -> i32;
            static fn GetOneValue() -> T;
            static fn InitializeCount() -> i32;
            static fn ScalarEquals(left: T, right: T) -> bool;
            virtual(3) fn ToString_0() -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn ToString_Il2CppString_IFormatProvider1(format: __il::Gc<__il::Il2CppString>, formatProvider: __il::Gc<crate::System::IFormatProvider>) -> __il::Gc<__il::Il2CppString> = "ToString";
            inst fn _ctor_ByRefMut3(existingRegister: __il::ByRefMut<crate::System::Numerics::Register>) = ".ctor";
            inst fn _ctor_Il2CppObject1(dataPointer: __il::Gc<__il::Il2CppObject>) = ".ctor";
            inst fn _ctor_Il2CppObject_i32_2(dataPointer: __il::Gc<__il::Il2CppObject>, offset: i32) = ".ctor";
            inst fn _ctor_T0(value: T) = ".ctor";
            static fn get_Count() -> i32;
            inst fn get_Item(index: i32) -> T;
            static fn get_Zero() -> crate::System::Numerics::Vector_1<T>;
            static fn op_Equality(left: crate::System::Numerics::Vector_1<T>, right: crate::System::Numerics::Vector_1<T>) -> bool;
            static fn op_Explicit(value: crate::System::Numerics::Vector_1<T>) -> crate::System::Numerics::Vector_1<u64>;
            static fn op_Inequality(left: crate::System::Numerics::Vector_1<T>, right: crate::System::Numerics::Vector_1<T>) -> bool;
        }
    }
}
#[cfg(feature = "cordl_class_System+Numerics+Vector_1+VectorSizeHelper")]
cordl_type! {
    #[il2cpp("System.Numerics", "Vector`1/VectorSizeHelper", feature = "System+Numerics+Vector_1+VectorSizeHelper")]
    struct Vector_1_VectorSizeHelper<T> {
        fields {
            pub _placeholder: crate::System::Numerics::Vector_1<T>,
            pub _byte: u8,
        }
    }
}
