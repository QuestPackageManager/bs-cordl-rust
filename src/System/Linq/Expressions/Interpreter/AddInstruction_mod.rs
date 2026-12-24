use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AddInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AddInstruction", feature = "System+Linq+Expressions+Interpreter+AddInstruction")]
    class AddInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = AddInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddDouble")]
            pub AddDouble = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddDouble;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddInt16")]
            pub AddInt16 = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddInt32")]
            pub AddInt32 = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddInt64")]
            pub AddInt64 = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddSingle")]
            pub AddSingle = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddSingle;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddUInt16")]
            pub AddUInt16 = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddUInt32")]
            pub AddUInt32 = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddInstruction+AddUInt64")]
            pub AddUInt64 = crate::System::Linq::Expressions::Interpreter::AddInstruction_AddUInt64;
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
