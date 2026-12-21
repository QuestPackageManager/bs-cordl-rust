use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NumericConvertInstruction+Unchecked"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NumericConvertInstruction/Unchecked", feature = "System+Linq+Expressions+Interpreter+NumericConvertInstruction+Unchecked")]
    class NumericConvertInstruction_Unchecked: crate::System::Linq::Expressions::Interpreter::NumericConvertInstruction {
        methods {
            virtual(11) fn Convert(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            inst fn ConvertDouble(obj: f64) -> __il::Gc<__il::Il2CppObject>;
            inst fn ConvertInt32(obj: i32) -> __il::Gc<__il::Il2CppObject>;
            inst fn ConvertInt64(obj: i64) -> __il::Gc<__il::Il2CppObject>;
            inst fn ConvertUInt64(obj: u64) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(from: crate::System::TypeCode, to: crate::System::TypeCode, isLiftedToNull: bool);
            inst fn _ctor(from: crate::System::TypeCode, to: crate::System::TypeCode, isLiftedToNull: bool) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
