use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+IntSwitchInstruction_1")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IntSwitchInstruction`1", feature = "System+Linq+Expressions+Interpreter+IntSwitchInstruction_1")]
    class IntSwitchInstruction_1<T>: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, i32>>,
        }
        methods {
            ctor fn New(cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, i32>>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(cases: __il::Gc<crate::System::Collections::Generic::Dictionary_2<T, i32>>) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
