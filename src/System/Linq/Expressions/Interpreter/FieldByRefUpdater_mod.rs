use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+FieldByRefUpdater")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "FieldByRefUpdater", feature = "System+Linq+Expressions+Interpreter+FieldByRefUpdater")]
    class FieldByRefUpdater: crate::System::Linq::Expressions::Interpreter::ByRefUpdater {
        fields {
            pub _object: crate::System::Nullable_1<crate::System::Linq::Expressions::Interpreter::LocalDefinition>,
            pub _field: __il::Gc<crate::System::Reflection::FieldInfo>,
        }
        methods {
            ctor fn New(obj: crate::System::Nullable_1<crate::System::Linq::Expressions::Interpreter::LocalDefinition>, field: __il::Gc<crate::System::Reflection::FieldInfo>, argumentIndex: i32);
            virtual(5) fn UndefineTemps(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>, locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>);
            virtual(4) fn Update(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(obj: crate::System::Nullable_1<crate::System::Linq::Expressions::Interpreter::LocalDefinition>, field: __il::Gc<crate::System::Reflection::FieldInfo>, argumentIndex: i32) = ".ctor";
        }
    }
}
