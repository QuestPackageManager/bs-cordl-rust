use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NewInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NewInstruction", feature = "System+Linq+Expressions+Interpreter+NewInstruction")]
    class NewInstruction: crate::System::Linq::Expressions::Interpreter::Instruction {
        fields {
            pub _constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>,
            pub _argumentCount: i32,
        }
        methods {
            inst fn GetArgs(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, first: i32) -> __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>;
            ctor fn New(constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, argumentCount: i32);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(constructor: __il::Gc<crate::System::Reflection::ConstructorInfo>, argumentCount: i32) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
