use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+FieldInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "FieldInstruction", feature = "System+Linq+Expressions+Interpreter+FieldInstruction")]
    class FieldInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = FieldInstruction_Methods {
        fields {
            pub _field: __il::Gc<crate::System::Reflection::FieldInfo>,
        }
        methods {
            ctor fn New(field: __il::Gc<crate::System::Reflection::FieldInfo>);
            virtual(3) fn ToString() -> __il::Gc<__il::Il2CppString>;
            inst fn _ctor(field: __il::Gc<crate::System::Reflection::FieldInfo>) = ".ctor";
        }
    }
}
