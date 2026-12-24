use crate::__cordl::prelude::*;
#[cfg(feature = "cordl_class_System+Linq+Expressions+Interpreter+NullableMethodCallInstruction")]
cordl_type! {
    #[il2cpp("System.Linq.Expressions.Interpreter", "NullableMethodCallInstruction", feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction")]
    class NullableMethodCallInstruction: crate::System::Linq::Expressions::Interpreter::Instruction, contract = NullableMethodCallInstruction_Methods {
        types {
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+EqualsClass")]
            pub EqualsClass = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_EqualsClass;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetHashCodeClass")]
            pub GetHashCodeClass = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_GetHashCodeClass;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValue")]
            pub GetValue = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_GetValue;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValueOrDefault")]
            pub GetValueOrDefault = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_GetValueOrDefault;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+GetValueOrDefault1")]
            pub GetValueOrDefault1 = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_GetValueOrDefault1;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+HasValue")]
            pub HasValue = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_HasValue;
            #[cfg(feature = "System+Linq+Expressions+Interpreter+NullableMethodCallInstruction+ToStringClass")]
            pub ToStringClass = crate::System::Linq::Expressions::Interpreter::NullableMethodCallInstruction_ToStringClass;
        }
        methods {
            static fn Create(method: __il::Gc<__il::Il2CppString>, argCount: i32, mi: __il::Gc<crate::System::Reflection::MethodInfo>) -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            static fn CreateGetValue() -> __il::Gc<crate::System::Linq::Expressions::Interpreter::Instruction>;
            ctor fn New();
            inst fn _ctor() = ".ctor";
            virtual(4) fn get_ConsumedStack() -> i32;
            virtual(9) fn get_InstructionName() -> __il::Gc<__il::Il2CppString>;
            virtual(5) fn get_ProducedStack() -> i32;
        }
    }
}
