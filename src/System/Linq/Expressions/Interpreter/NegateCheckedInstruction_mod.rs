use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NegateCheckedInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NegateCheckedInstruction", feature = "System+Linq+Expressions+Interpreter+NegateCheckedInstruction")]
    class NegateCheckedInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = NegateCheckedInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateCheckedInstruction+NegateCheckedInt16")]
            pub NegateCheckedInt16 = crate::System::Linq::Expressions::Interpreter::NegateCheckedInstruction_NegateCheckedInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateCheckedInstruction+NegateCheckedInt32")]
            pub NegateCheckedInt32 = crate::System::Linq::Expressions::Interpreter::NegateCheckedInstruction_NegateCheckedInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateCheckedInstruction+NegateCheckedInt64")]
            pub NegateCheckedInt64 = crate::System::Linq::Expressions::Interpreter::NegateCheckedInstruction_NegateCheckedInt64;
        }
        methods {
            static fn Create(_cordl_type: __il::Gc<crate::System::Type>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
