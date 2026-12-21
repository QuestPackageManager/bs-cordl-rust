use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+StoreStaticFieldInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "StoreStaticFieldInstruction", feature = "System+Linq+Expressions+Interpreter+StoreStaticFieldInstruction")]
    class StoreStaticFieldInstruction: crate::System::Linq::Expressions::Interpreter::FieldInstruction {
        methods {
            ctor fn New(field: __il::Gc<crate::System::Reflection::FieldInfo>);
            virtual(8) fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>) -> i32;
            inst fn _ctor(field: __il::Gc<crate::System::Reflection::FieldInfo>) = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
