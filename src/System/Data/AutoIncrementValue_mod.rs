use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Data+AutoIncrementValue")]
cordl_type! {
    #[il2cpp("System.Data", "AutoIncrementValue", feature = "System+Data+AutoIncrementValue")]
    class AutoIncrementValue: __il::Il2CppObject, contract = AutoIncrementValue_Methods {
        fields {
            pub _Auto_k__BackingField: bool,
        }
        methods {
            inst fn Clone() -> __il::Gc<crate::System::Data::AutoIncrementValue>;
            abstract(13) fn MoveAfter();
            ctor fn New();
            abstract(11) fn SetCurrent(value: __il::Gc<__il::Il2CppObject>, formatProvider: __il::Gc<crate::System::IFormatProvider>);
            abstract(12) fn SetCurrentAndIncrement(value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor() = ".ctor";
            inst fn get_Auto() -> bool;
            abstract(4) fn get_Current() -> __il::Gc<__il::Il2CppObject>;
            abstract(10) fn get_DataType() -> __il::Gc<crate::System::Type>;
            abstract(6) fn get_Seed() -> i64;
            abstract(8) fn get_Step() -> i64;
            inst fn set_Auto(value: bool);
            abstract(5) fn set_Current(value: __il::Gc<__il::Il2CppObject>);
            abstract(7) fn set_Seed(value: i64);
            abstract(9) fn set_Step(value: i64);
        }
    }
}
