use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+AddOvfInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "AddOvfInstruction", feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction")]
    class AddOvfInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = AddOvfInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfInt16")]
            pub AddOvfInt16 = crate::System::Linq::Expressions::Interpreter::AddOvfInstruction_AddOvfInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfInt32")]
            pub AddOvfInt32 = crate::System::Linq::Expressions::Interpreter::AddOvfInstruction_AddOvfInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfInt64")]
            pub AddOvfInt64 = crate::System::Linq::Expressions::Interpreter::AddOvfInstruction_AddOvfInt64;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfUInt16")]
            pub AddOvfUInt16 = crate::System::Linq::Expressions::Interpreter::AddOvfInstruction_AddOvfUInt16;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfUInt32")]
            pub AddOvfUInt32 = crate::System::Linq::Expressions::Interpreter::AddOvfInstruction_AddOvfUInt32;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+AddOvfInstruction+AddOvfUInt64")]
            pub AddOvfUInt64 = crate::System::Linq::Expressions::Interpreter::AddOvfInstruction_AddOvfUInt64;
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
