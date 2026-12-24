use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "InitializeLocalInstruction", feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction")]
    class InitializeLocalInstruction: crate::System::Linq::Expressions::Interpreter::LocalAccessInstruction, contract = InitializeLocalInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableBox")]
            pub ImmutableBox = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ImmutableBox;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableRefBox")]
            pub ImmutableRefBox = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ImmutableRefBox;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ImmutableValue")]
            pub ImmutableValue = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ImmutableValue;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+MutableBox")]
            pub MutableBox = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_MutableBox;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+MutableValue")]
            pub MutableValue = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_MutableValue;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+Parameter")]
            pub Parameter = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_Parameter;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+ParameterBox")]
            pub ParameterBox = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_ParameterBox;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+InitializeLocalInstruction+Reference")]
            pub Reference = crate::System::Linq::Expressions::Interpreter::InitializeLocalInstruction_Reference;
        }
        methods {
            ctor fn New(index: i32);
            inst fn _ctor(index: i32) = ".ctor";
        }
    }
}
