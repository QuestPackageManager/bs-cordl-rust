use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+DivInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "DivInstruction", feature = "System+Linq+Expressions+Interpreter+DivInstruction")]
    class DivInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = DivInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivDouble")]
            pub DivDouble = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivInt16")]
            pub DivInt16 = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivInt32")]
            pub DivInt32 = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivInt64")]
            pub DivInt64 = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivSingle")]
            pub DivSingle = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivUInt16")]
            pub DivUInt16 = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivUInt32")]
            pub DivUInt32 = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+DivInstruction+DivUInt64")]
            pub DivUInt64 = crate::System::Linq::Expressions::Interpreter::DivInstruction_DivUInt64;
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
