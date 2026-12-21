use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LoadObjectInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LoadObjectInstruction", feature = "System+Linq+Expressions+Interpreter+LoadObjectInstruction")]
    class LoadObjectInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _value: __il::Gc<__il::Il2CppObject>,
        }
        methods {
            ctor fn New(value: __il::Gc<__il::Il2CppObject>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(value: __il::Gc<__il::Il2CppObject>) = ".ctor";
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
