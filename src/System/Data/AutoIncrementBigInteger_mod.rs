use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+AutoIncrementBigInteger")]
cordl_type! {
    #[il2cpp("System.Data", "AutoIncrementBigInteger", feature = "System+Data+AutoIncrementBigInteger")]
    class AutoIncrementBigInteger: crate::System::Data::AutoIncrementValue {
        fields {
            pub _current: crate::System::Numerics::BigInteger,
            pub _seed: i64,
            pub _step: crate::System::Numerics::BigInteger,
        }
        methods {
            inst fn BoundaryCheck(value: crate::System::Numerics::BigInteger) -> bool;
            virtual(13) fn MoveAfter();
            ctor fn New();
            virtual(11) fn SetCurrent(value: __il::Gc<__il::Il2CppObject>, formatProvider: __il::Gc<crate::System::IFormatProvider>);
            virtual(12) fn SetCurrentAndIncrement(value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            virtual(10) fn get_DataType() -> __il::Gc<crate::System::Type>;
            virtual(6) fn get_Seed() -> i64;
            virtual(8) fn get_Step() -> i64;
            virtual(5) fn set_Current(value: __il::Gc<__il::Il2CppObject>);
            virtual(7) fn set_Seed(value: i64);
            virtual(9) fn set_Step(value: i64);
        }
    }
}
