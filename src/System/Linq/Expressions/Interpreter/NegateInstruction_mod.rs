use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NegateInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NegateInstruction", feature = "System+Linq+Expressions+Interpreter+NegateInstruction")]
    class NegateInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = NegateInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateInstruction+NegateDouble")]
            pub NegateDouble = crate::System::Linq::Expressions::Interpreter::NegateInstruction_NegateDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateInstruction+NegateInt16")]
            pub NegateInt16 = crate::System::Linq::Expressions::Interpreter::NegateInstruction_NegateInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateInstruction+NegateInt32")]
            pub NegateInt32 = crate::System::Linq::Expressions::Interpreter::NegateInstruction_NegateInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateInstruction+NegateInt64")]
            pub NegateInt64 = crate::System::Linq::Expressions::Interpreter::NegateInstruction_NegateInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NegateInstruction+NegateSingle")]
            pub NegateSingle = crate::System::Linq::Expressions::Interpreter::NegateInstruction_NegateSingle;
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
