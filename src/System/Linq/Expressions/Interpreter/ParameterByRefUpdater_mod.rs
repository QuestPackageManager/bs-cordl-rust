use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+ParameterByRefUpdater")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "ParameterByRefUpdater", feature = "System+Linq+Expressions+Interpreter+ParameterByRefUpdater")]
    class ParameterByRefUpdater: crate::System::Linq::Expressions::Interpreter::ByRefUpdater {
        fields {
            pub _parameter: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>,
        }
        methods {
            ctor fn New(parameter: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>, argumentIndex: i32);
            virtual(4) fn Update(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(parameter: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>, argumentIndex: i32) = ".ctor";
        }
    }
}
