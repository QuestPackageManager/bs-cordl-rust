use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LocalVariables")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LocalVariables", feature = "System+Linq+Expressions+Interpreter+LocalVariables")]
    class LocalVariables: __il::Il2CppObject {
        fields {
            pub _variables: __il::Gc<crate::System::Linq::Expressions::Interpreter::HybridReferenceDictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables_VariableScope>>>,
            pub _closureVariables: __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>,
            pub _localCount: i32,
            pub _maxLocalCount: i32,
        }
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+LocalVariables+VariableScope")]
            pub VariableScope = crate::System::Linq::Expressions::Interpreter::LocalVariables_VariableScope;
        }
        methods {
            inst fn AddClosureVariable(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>;
            inst fn Box(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>);
            inst fn DefineLocal(variable: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, start: i32) -> crate::System::Linq::Expressions::Interpreter::LocalDefinition;
            ctor fn New();
            inst fn TryGetLocalOrClosure(var: __il::Gc<crate::System::Linq::Expressions::ParameterExpression>, local: __il::ByRefMut<__il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>) -> bool;
            inst fn UndefineLocal(definition: crate::System::Linq::Expressions::Interpreter::LocalDefinition, end: i32);
            inst fn _ctor() = ".ctor";
            inst fn get_ClosureVariables() -> __il::Gc<crate::System::Collections::Generic::Dictionary_2<__il::Gc<crate::System::Linq::Expressions::ParameterExpression>, __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>>>;
            inst fn get_LocalCount() -> i32;
        }
    }
}
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LocalVariables+VariableScope")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LocalVariables/VariableScope", feature = "System+Linq+Expressions+Interpreter+LocalVariables+VariableScope")]
    class LocalVariables_VariableScope: __il::Il2CppObject {
        fields {
            pub Start: i32,
            pub Stop: i32,
            pub Variable: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>,
            pub Parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables_VariableScope>,
            pub ChildScopes: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables_VariableScope>>>,
        }
        methods {
            ctor fn New(variable: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>, start: i32, parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables_VariableScope>);
            inst fn _ctor(variable: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariable>, start: i32, parent: __il::Gc<crate::System::Linq::Expressions::Interpreter::LocalVariables_VariableScope>) = ".ctor";
        }
    }
}
