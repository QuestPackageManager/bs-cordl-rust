use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+Interpreter")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "Interpreter", feature = "System+Linq+Expressions+Interpreter+Interpreter")]
    class Interpreter: __il::Il2CppObject {
        fields {
            pub _instructions: crate::System::Linq::Expressions::Interpreter::InstructionArray,
            pub _objects: __il::Gc<__il::Il2CppArray<__il::Gc<__il::Il2CppObject>>>,
            pub _labels: __il::Gc<__il::Il2CppArray<crate::System::Linq::Expressions::Interpreter::RuntimeLabel>>,
            pub _debugInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>>>,
            pub _Name_k__BackingField: __il::Gc<__il::Il2CppString>,
            pub _LocalCount_k__BackingField: i32,
            pub _ClosureVariables_k__BackingField: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>,
        }
        methods {
            ctor fn New(name: __il::Gc<__il::Il2CppString>, locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>, instructions: crate::System::Linq::Expressions::Interpreter::InstructionArray, debugInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>>>);
            inst fn Run(frame: __il::Gc<crate::System::Linq::Expressions::Interpreter::InterpretedFrame>);
            inst fn _ctor(name: __il::Gc<__il::Il2CppString>, locals: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables>, instructions: crate::System::Linq::Expressions::Interpreter::InstructionArray, debugInfos: __il::Gc<__il::Il2CppArray<__il::Gc<crate::System::Linq::Expressions::Interpreter::DebugInfo>>>) = ".ctor";
            inst fn get_ClosureSize() -> i32;
            inst fn get_ClosureVariables() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>;
            inst fn get_Instructions() -> crate::System::Linq::Expressions::Interpreter::InstructionArray;
            inst fn get_LocalCount() -> i32;
            inst fn get_Name() -> __il::Gc<__il::Il2CppString>;
        }
    }
}
