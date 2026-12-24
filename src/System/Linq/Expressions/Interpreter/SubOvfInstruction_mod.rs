use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+SubOvfInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "SubOvfInstruction", feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction")]
    class SubOvfInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = SubOvfInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction+SubOvfInt16")]
            pub SubOvfInt16 = crate::System::Linq::Expressions::Interpreter::SubOvfInstruction_SubOvfInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction+SubOvfInt32")]
            pub SubOvfInt32 = crate::System::Linq::Expressions::Interpreter::SubOvfInstruction_SubOvfInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction+SubOvfInt64")]
            pub SubOvfInt64 = crate::System::Linq::Expressions::Interpreter::SubOvfInstruction_SubOvfInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction+SubOvfUInt16")]
            pub SubOvfUInt16 = crate::System::Linq::Expressions::Interpreter::SubOvfInstruction_SubOvfUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction+SubOvfUInt32")]
            pub SubOvfUInt32 = crate::System::Linq::Expressions::Interpreter::SubOvfInstruction_SubOvfUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+SubOvfInstruction+SubOvfUInt64")]
            pub SubOvfUInt64 = crate::System::Linq::Expressions::Interpreter::SubOvfInstruction_SubOvfUInt64;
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
