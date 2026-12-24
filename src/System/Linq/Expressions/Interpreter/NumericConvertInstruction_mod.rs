use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NumericConvertInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NumericConvertInstruction", feature = "System+Linq+Expressions+Interpreter+NumericConvertInstruction")]
    class NumericConvertInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = NumericConvertInstruction_Methods {
        fields {
            pub _from: crate::System::TypeCode,
            pub _to: crate::System::TypeCode,
            pub _isLiftedToNull: bool,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NumericConvertInstruction+Checked")]
            pub Checked = crate::System::Linq::Expressions::Interpreter::NumericConvertInstruction_Checked;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NumericConvertInstruction+ToUnderlying")]
            pub ToUnderlying = crate::System::Linq::Expressions::Interpreter::NumericConvertInstruction_ToUnderlying;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NumericConvertInstruction+Unchecked")]
            pub Unchecked = crate::System::Linq::Expressions::Interpreter::NumericConvertInstruction_Unchecked;
        }
        methods {
            abstract(11) fn Convert(obj: __il::Gc<__il::Il2CppObject>) -> __il::Gc<__il::Il2CppObject>;
            ctor fn New(from: crate::System::TypeCode, to: crate::System::TypeCode, isLiftedToNull: bool);
            inst fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(from: crate::System::TypeCode, to: crate::System::TypeCode, isLiftedToNull: bool) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
