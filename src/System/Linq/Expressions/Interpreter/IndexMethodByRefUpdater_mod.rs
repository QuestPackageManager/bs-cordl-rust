use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+IndexMethodByRefUpdater")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "IndexMethodByRefUpdater", feature = "System+Linq+Expressions+Interpreter+IndexMethodByRefUpdater")]
    class IndexMethodByRefUpdater: crate::System::Linq::Expressions::Interpreter::ByRefUpdater {
        fields {
            pub _indexer: __il::Gc<crate::System::Reflection::MethodInfo>,
            pub _obj: crate::System::Nullable_1<crate::System::Linq::Expressions::Interpreter::LocalDefinition>,
            pub _args: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::LocalDefinition>>,
        }
        methods {
            ctor fn New(obj: crate::System::Nullable_1<crate::System::Linq::Expressions::Interpreter::LocalDefinition>, args: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::LocalDefinition>>, indexer: __il::Gc<crate::System::Reflection::MethodInfo>, argumentIndex: i32);
            virtual(5) fn UndefineTemps(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>, locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>);
            virtual(4) fn Update(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>, value: __il::Gc<__il::Il2CppObject>);
            inst fn _ctor(obj: crate::System::Nullable_1<crate::System::Linq::Expressions::Interpreter::LocalDefinition>, args: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::LocalDefinition>>, indexer: __il::Gc<crate::System::Reflection::MethodInfo>, argumentIndex: i32) = ".ctor";
        }
    }
}
