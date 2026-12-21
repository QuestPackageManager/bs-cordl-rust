use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+LabelInfo")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "LabelInfo", feature = "System+Linq+Expressions+Interpreter+LabelInfo")]
    class LabelInfo: __il::Il2CppObject {
        fields {
            pub _node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>,
            pub _label: __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>,
            pub _definitions: __il::Gc<__il::Il2CppObject>,
            pub _references: __il::Gc<crate::System::Collections::Generic::List_1<__il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>>>,
            pub _acrossBlockJump: bool,
        }
        methods {
            inst fn AddDefinition(scope: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>);
            static fn CommonNode<T>(first: T, second: T, parent: __il::Gc<crate::System::Func_2<T, T>>) -> T;
            inst fn Define(block: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>);
            inst fn DefinedIn(scope: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>) -> bool;
            inst fn EnsureLabel(compiler: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightCompiler>);
            inst fn FirstDefinition() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>;
            inst fn GetLabel(compiler: __il::Gc<crate::System::Linq::Expressions::Interpreter::LightCompiler>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::BranchLabel>;
            ctor fn New(node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>);
            inst fn Reference(block: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>);
            inst fn ValidateFinish();
            inst fn ValidateJump(reference: __il::Gc<crate::System::Linq::Expressions::Interpreter::LabelScopeInfo>);
            inst fn _ctor(node: __il::Gc<crate::System::Linq::Expressions::LabelTarget>) = ".ctor";
            inst fn get_HasDefinitions() -> bool;
            inst fn get_HasMultipleDefinitions() -> bool;
        }
    }
}
