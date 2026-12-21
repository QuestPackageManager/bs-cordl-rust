use crate::__cordl::prelude::*;
#[cfg(
    feature = "cordl_class_System+Linq+Expressions+Interpreter+NumericConvertInstruction+ToUnderlying"
)]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NumericConvertInstruction/ToUnderlying", feature = "System+Linq+Expressions+Interpreter+NumericConvertInstruction+ToUnderlying")]
    class NumericConvertInstruction_ToUnderlying: crate::System::Linq::Expressions::Interpreter::NumericConvertInstruction {
        methods {
            virtual(11) fn Convert(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(to: crate::System::TypeCode, isLiftedToNull: bool);
            inst fn _ctor(to: crate::System::TypeCode, isLiftedToNull: bool) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
