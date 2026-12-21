use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+BranchLabel")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "BranchLabel", feature = "System+Linq+Expressions+Interpreter+BranchLabel")]
    class BranchLabel: __il::Il2CppObject {
        fields {
            pub _targetIndex: i32,
            pub _stackDepth: i32,
            pub _continuationStackDepth: i32,
            pub _forwardBranchFixups: __il::Gc<crate::System::Collections::Generic::List_1<i32>>,
            pub _LabelIndex_k__BackingField: i32,
        }
        methods {
            inst fn AddBranch(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>, branchIndex: i32);
            inst fn FixupBranch(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>, branchIndex: i32);
            inst fn Mark(instructions: __il::Gc<crate::System::Linq::Expressions::Interpreter::InstructionList>);
            ctor fn New();
            inst fn ToRuntimeLabel() -> crate::System::Linq::Expressions::Interpreter::RuntimeLabel;
            inst fn _ctor() = ".ctor";
            inst fn get_HasRuntimeLabel() -> bool;
            inst fn get_LabelIndex() -> i32;
            inst fn get_TargetIndex() -> i32;
            inst fn set_LabelIndex(value: i32);
        }
    }
}
