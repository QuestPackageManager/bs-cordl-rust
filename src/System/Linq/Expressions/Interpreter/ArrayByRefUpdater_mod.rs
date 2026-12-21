use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ArrayByRefUpdater")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ArrayByRefUpdater", feature = "System+Linq+Expressions+Interpreter+ArrayByRefUpdater")]
    class ArrayByRefUpdater: crate::System::Linq::Expressions::Interpreter::ByRefUpdater {
        fields {
            pub _array: crate::System::Linq::Expressions::Interpreter::LocalDefinition,
            pub _index: crate::System::Linq::Expressions::Interpreter::LocalDefinition,
        }
        methods {
            ctor fn New(array: crate::System::Linq::Expressions::Interpreter::LocalDefinition, index: crate::System::Linq::Expressions::Interpreter::LocalDefinition, argumentIndex: i32);
            virtual(5) fn UndefineTemps(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>, locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>);
            virtual(4) fn Update(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(array: crate::System::Linq::Expressions::Interpreter::LocalDefinition, index: crate::System::Linq::Expressions::Interpreter::LocalDefinition, argumentIndex: i32) = ".ctor";
        }
    }
}
