use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+SubInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "SubInstruction", feature = "System+Linq+Expressions+Interpreter+SubInstruction")]
    class SubInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = SubInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubDouble")]
            pub SubDouble = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubInt16")]
            pub SubInt16 = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubInt32")]
            pub SubInt32 = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubInt64")]
            pub SubInt64 = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubSingle")]
            pub SubSingle = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubUInt16")]
            pub SubUInt16 = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubUInt32")]
            pub SubUInt32 = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubInstruction+SubUInt64")]
            pub SubUInt64 = crate::System::Linq::Expressions::Interpreter::SubInstruction_SubUInt64;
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
