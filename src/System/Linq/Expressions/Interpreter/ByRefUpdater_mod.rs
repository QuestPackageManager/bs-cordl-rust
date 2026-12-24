use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ByRefUpdater")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ByRefUpdater", feature = "System+Linq+Expressions+Interpreter+ByRefUpdater")]
    class ByRefUpdater: __il::Il2CppObject, contract = ByRefUpdater_Methods {
        fields {
            pub ArgumentIndex: i32,
        }
        methods {
            ctor fn New(argumentIndex: i32);
            virtual(5) fn UndefineTemps(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>, locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>);
            abstract(4) fn Update(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(argumentIndex: i32) = ".ctor";
        }
    }
}
