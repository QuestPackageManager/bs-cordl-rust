use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ThrowInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ThrowInstruction", feature = "System+Linq+Expressions+Interpreter+ThrowInstruction")]
    class ThrowInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _hasResult: bool,
            pub _rethrow: bool,
        }
        methods {
            ctor fn New(hasResult: bool, isRethrow: bool);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            static fn WrapThrownObject(thrown: __il::Gc<__il::Il2CppObject>) -> __il::Gc<crate::System::Exception>;
            inst fn _ctor(hasResult: bool, isRethrow: bool) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
